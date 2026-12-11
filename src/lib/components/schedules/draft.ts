// A schedule as the form edits it (text fields), and back. Keys the form doesn't show are kept.
import type { Schedule, ScheduleLine, PeriodView } from "$lib/api";
import { moneyInput, parseMoney } from "$lib/money";
import { formatDate } from "../invoices/format";

/** `ask`: the quantity is entered per period when billing (`quantity = "ask"`). */
export type LineDraft = {
	service: string;
	description: string;
	quantity: string;
	ask: boolean;
	rate: string;
};
export type Draft = {
	name: string;
	client: string;
	cadence: string;
	workweek: boolean;
	starts_on: string;
	include_current: boolean;
	combine: boolean;
	notes: string;
	lines: LineDraft[];
};

export const CADENCES = [
	{ value: "weekly", label: "Every week" },
	{ value: "biweekly", label: "Every two weeks" },
	{ value: "monthly", label: "Every month" },
	{ value: "quarterly", label: "Every quarter" },
	{ value: "yearly", label: "Every year" },
	{ value: "none", label: "Only when I make one" },
];

/** The cadences whose periods are weeks. */
export const WEEKS = ["weekly", "biweekly"];

/** "week", "month": what one period of the cadence is called. */
export function periodWord(cadence: string, n: number): string {
	const one =
		{
			weekly: "week",
			biweekly: "fortnight",
			monthly: "month",
			quarterly: "quarter",
			yearly: "year",
		}[cadence] ?? "period";
	return n === 1 ? one : `${one}s`;
}

export function toDraft(s: Schedule, currency?: string | null): Draft {
	return {
		name: s.name ?? "",
		client: s.client ?? "",
		cadence: s.cadence || "weekly",
		workweek: (s.period_display ?? "workweek") === "workweek",
		starts_on: s.starts_on ?? "",
		include_current: s.include_current_period ?? false,
		combine: s.combine ?? false,
		notes: s.notes ?? "",
		lines: (s.lines ?? []).map((l) => ({
			service: l.service ?? "",
			description: l.description ?? "",
			quantity: typeof l.quantity === "number" ? String(l.quantity) : "",
			ask: l.quantity === "ask",
			rate: moneyInput(l.rate, currency),
		})),
	};
}

/** The schedule to save: `base` (as read) with the form's values over it. */
export function fromDraft(d: Draft, base: Schedule, currency?: string | null): Schedule {
	const text = (v: string) => (v.trim() ? v.trim() : undefined);
	const lines: ScheduleLine[] = d.lines.map((l, i) => {
		const old = (base.lines ?? [])[i] ?? {};
		const q = l.quantity.trim() ? Number(l.quantity.replace(",", ".")) : null;
		return {
			...old,
			service: text(l.service),
			description: text(l.description),
			quantity: l.ask ? "ask" : q != null && Number.isFinite(q) ? q : null,
			rate: parseMoney(l.rate, currency) ?? null,
		};
	});
	return {
		...base,
		name: text(d.name),
		client: d.client,
		cadence: d.cadence,
		// Only a week can read Monday to Friday; other cadences show their whole period.
		period_display: WEEKS.includes(d.cadence) ? (d.workweek ? "workweek" : "full") : undefined,
		starts_on: d.cadence === "none" ? "" : d.starts_on,
		include_current_period: d.include_current,
		combine: d.combine,
		notes: text(d.notes),
		lines,
	};
}

/** A rate the form can't read, by line index. */
export function badRates(d: Draft, currency?: string | null): number[] {
	return d.lines.flatMap((l, i) =>
		l.rate.trim() && parseMoney(l.rate, currency) === undefined ? [i] : [],
	);
}

/** "7 Sep 2026 to 11 Sep 2026": the days a period prints. */
export function periodText(p: PeriodView): string {
	return `${formatDate(p.shown_start)} to ${formatDate(p.shown_end)}`;
}

/** The Monday of the week `iso` is in: a weekly schedule's usual first day. */
export function mondayOf(iso: string): string {
	const [y, m, d] = iso.split("-").map(Number);
	const day = new Date(Date.UTC(y, m - 1, d));
	day.setUTCDate(day.getUTCDate() - ((day.getUTCDay() + 6) % 7));
	return day.toISOString().slice(0, 10);
}
