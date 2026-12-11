// Finding invoices: what a typed word means for one (a month, a year, a status, an amount), used
// by the command palette, and the Invoices list's filters. Both work on the list already loaded.
import type { InvoiceCard } from "$lib/api";

export type Status = "outstanding" | "overdue" | "paid" | "draft" | "cancelled";

export type Filters = {
	/** The client's and the billing company's file names. */
	client: string | null;
	company: string | null;
	status: Status | null;
	/** Issue dates, inclusive (YYYY-MM-DD). */
	from: string | null;
	to: string | null;
	/** Totals in minor units, inclusive. */
	min: number | null;
	max: number | null;
};

export const NO_FILTERS: Filters = {
	client: null,
	company: null,
	status: null,
	from: null,
	to: null,
	min: null,
	max: null,
};

const MONTHS = [
	["jan", "january"],
	["feb", "february"],
	["mar", "march"],
	["apr", "april"],
	["may", "may"],
	["jun", "june"],
	["jul", "july"],
	["aug", "august"],
	["sep", "september", "sept"],
	["oct", "october"],
	["nov", "november"],
	["dec", "december"],
];

/** Whether the invoice is in that state. */
export function is(card: InvoiceCard, status: Status): boolean {
	switch (status) {
		case "draft":
			return card.status === "draft";
		case "cancelled":
			return card.status === "cancelled";
		case "paid":
			return card.status === "paid";
		case "overdue":
			return card.overdue;
		case "outstanding":
			return ["sent", "partially_paid"].includes(card.status) && (card.owed ?? 0) > 0;
	}
}

const STATUS_WORDS: Record<string, (c: InvoiceCard) => boolean> = {
	unpaid: (c) => is(c, "outstanding"),
	outstanding: (c) => is(c, "outstanding"),
	open: (c) => is(c, "outstanding"),
	overdue: (c) => is(c, "overdue"),
	paid: (c) => is(c, "paid"),
	draft: (c) => is(c, "draft"),
	drafts: (c) => is(c, "draft"),
	sent: (c) => !["draft", "cancelled"].includes(c.status),
	cancelled: (c) => is(c, "cancelled"),
	canceled: (c) => is(c, "cancelled"),
};

/** A month the word names: [year or null, 1 to 12], or null. */
function month(word: string): [number | null, number] | null {
	const ym = word.match(/^(\d{4})[-./](\d{1,2})$/) ?? null;
	if (ym) return [Number(ym[1]), Number(ym[2])];
	const my = word.match(/^(\d{1,2})[-./](\d{4})$/);
	if (my) return [Number(my[2]), Number(my[1])];
	const i = MONTHS.findIndex((names) => names.includes(word));
	return i < 0 ? null : [null, i + 1];
}

/** An amount the word names, in minor units, or null. "250", "250.00", "250,00", "1,250.50". */
export function parseAmount(word: string): number | null {
	if (!/^\d[\d.,]*$/.test(word)) return null;
	const cents = word.match(/^(.*)[.,](\d{2})$/);
	const whole = (cents ? cents[1] : word).replace(/[.,](?=\d{3}(\D|$))/g, "");
	if (!/^\d+$/.test(whole)) return null;
	return Number(whole) * 100 + (cents ? Number(cents[2]) : 0);
}

/** Whether `word` (one word of a query) describes this invoice by its meaning, not its text. */
export function means(word: string, card: InvoiceCard): boolean {
	const w = word.toLowerCase();
	const status = STATUS_WORDS[w];
	if (status) return status(card);
	const date = card.issue_date;
	const m = month(w);
	if (m) {
		if (!date) return false;
		const [y, mo] = [Number(date.slice(0, 4)), Number(date.slice(5, 7))];
		return mo === m[1] && (m[0] === null || m[0] === y);
	}
	if (/^(19|20)\d{2}$/.test(w)) return date?.startsWith(w) ?? false;
	const a = parseAmount(w);
	return a !== null && card.total === a;
}

/** Whether the invoice passes every filter set. */
export function passes(card: InvoiceCard, f: Filters): boolean {
	if (f.client && card.client !== f.client) return false;
	if (f.company && card.identity !== f.company) return false;
	if (f.status && !is(card, f.status)) return false;
	if (f.from && (!card.issue_date || card.issue_date < f.from)) return false;
	if (f.to && (!card.issue_date || card.issue_date > f.to)) return false;
	if (f.min !== null && (card.total ?? 0) < f.min) return false;
	if (f.max !== null && (card.total ?? 0) > f.max) return false;
	return true;
}

export type DatePreset = "this-month" | "last-month" | "this-year" | "last-year";

/** The first and last day a preset covers, counted from `today` (YYYY-MM-DD). */
export function range(preset: DatePreset, today: string): [string, string] {
	const y = Number(today.slice(0, 4));
	const m = Number(today.slice(5, 7));
	const pad = (n: number) => String(n).padStart(2, "0");
	const lastDay = (yy: number, mm: number) => new Date(Date.UTC(yy, mm, 0)).getUTCDate();
	const month = (yy: number, mm: number): [string, string] => [
		`${yy}-${pad(mm)}-01`,
		`${yy}-${pad(mm)}-${pad(lastDay(yy, mm))}`,
	];
	switch (preset) {
		case "this-month":
			return month(y, m);
		case "last-month":
			return m === 1 ? month(y - 1, 12) : month(y, m - 1);
		case "this-year":
			return [`${y}-01-01`, `${y}-12-31`];
		case "last-year":
			return [`${y - 1}-01-01`, `${y - 1}-12-31`];
	}
}
