// The company form's working copy. A draft keeps the company as read (`base`) so keys the app
// doesn't know survive, on the company and on every list item (items are copied whole and edited
// in place). Empty values are dropped on the way back, so the file loses them (VAULT-05).

import { moneyInput, parseMoney } from "$lib/money";
import {
	copy,
	customFields,
	filled,
	lines,
	put,
	putList,
	trimmed,
	type CustomField,
	type Labeled,
} from "../record/fields";

export type { CustomField, Labeled };

export type PaymentAccount = {
	id: string;
	currencies?: string[];
	fields?: Labeled[];
	[extra: string]: unknown;
};
export type Numbering = {
	pattern?: string;
	prefix?: string;
	scope?: string;
	reset?: string;
	seq_padding?: number;
	[extra: string]: unknown;
};
export type Identity = {
	name: string;
	display_name?: string;
	country?: string;
	address?: string[];
	email?: string;
	logo?: string;
	signature?: string;
	signature_text?: string;
	default_currency?: string;
	/** The PDF's paper, a Typst paper name; none = A4. */
	paper?: string;
	ids?: Labeled[];
	numbering?: Numbering;
	payment_accounts?: PaymentAccount[];
	custom?: CustomField[];
	tax?: string;
	tax_abroad?: string;
	tax_thresholds?: Threshold[];
	[extra: string]: unknown;
};
export type Threshold = {
	amount?: number;
	currency?: string;
	window?: string;
	months?: number;
	basis?: string;
	label?: string;
	[extra: string]: unknown;
};

/** One VAT limit as the form edits it (F043). */
export type LimitDraft = {
	/** The limit as read, so keys the form doesn't show are kept. */
	base: Threshold;
	label: string;
	/** As typed, in `currency`. */
	amount: string;
	currency: string;
	/** `rolling` | `calendar-year` | `previous-year` | something typed by hand (kept). */
	window: string;
	months: string;
	/** `paid` | `supplied`. */
	basis: string;
};

export function limitDraft(t: Threshold): LimitDraft {
	return {
		base: copy(t),
		label: t.label ?? "",
		amount: moneyInput(t.amount, t.currency),
		currency: t.currency ?? "",
		window: t.window ?? "rolling",
		months: t.months == null ? (t.window && t.window !== "rolling" ? "" : "12") : String(t.months),
		basis: t.basis ?? "supplied",
	};
}

function fromLimit(l: LimitDraft): Threshold {
	const t: Threshold = copy(l.base);
	const amount = parseMoney(l.amount, l.currency);
	if (amount != null) t.amount = amount;
	else if (amount === null) delete t.amount;
	put(t, "label", l.label);
	put(t, "currency", l.currency);
	put(t, "window", l.window);
	// "supplied" is what an unset basis means: written only when it was there or differs.
	if (l.basis !== "supplied" || "basis" in l.base) put(t, "basis", l.basis);
	// Months belong to a rolling window; a window typed in the file keeps its months.
	const months = l.months.trim();
	if (l.window === "calendar-year" || l.window === "previous-year" || months === "")
		delete t.months;
	else if (/^[1-9]\d*$/.test(months)) t.months = Number(months);
	return t;
}

/** The paper a company's PDFs are on when its file names none. */
export const DEFAULT_PAPER = "a4";

/** The paper sizes the form offers; another typed into the file by hand is shown as it is. */
export function paperItems(current: string): { value: string; label: string }[] {
	const items = [
		{ value: "a4", label: "A4" },
		{ value: "us-letter", label: "US Letter" },
	];
	if (!items.some((i) => i.value === current)) items.push({ value: current, label: current });
	return items;
}

/** "" = not set in the file (left as it is). */
export type Format = "" | "slash" | "year" | "dash" | "client" | "custom";

export type Draft = {
	base: Identity;
	name: string;
	display_name: string;
	country: string;
	address: string;
	email: string;
	default_currency: string;
	/** "a4", "us-letter", or a paper typed into the file by hand. */
	paper: string;
	signature_text: string;
	ids: Labeled[];
	payment_accounts: (PaymentAccount & { currencies: string[]; fields: Labeled[] })[];
	custom: CustomField[];
	prefix: string;
	format: Format;
	pattern: string;
	reset: string;
	/** Tax code id for clients at home (or every client); "" = automatic. */
	tax: string;
	/** Tax code id for clients abroad; "" = the same as at home. */
	taxAbroad: string;
	/** VAT registration limits to watch. */
	limits: LimitDraft[];
};

const FORMATS: Record<
	Exclude<Format, "" | "custom">,
	{ pattern: string; padding?: number; perClient?: true }
> = {
	slash: { pattern: "{{identity.prefix}}-{{seq}}/{{year}}" },
	year: { pattern: "{{year}}-{{seq}}", padding: 3 },
	dash: { pattern: "{{identity.prefix}}-{{year}}-{{seq}}", padding: 4 },
	// Each client's own series, with the client's prefix (`{{prefix}}`); always yearly.
	client: { pattern: "{{prefix}}-{{seq}}/{{yy}}", padding: 2, perClient: true },
};

/** The choices for "Invoice numbers", shown with the company's prefix and this year. */
export function numberFormats(prefix: string, year: number) {
	const p = prefix.trim() || "PRE";
	return [
		{ value: "slash", label: `${p}-1/${year}` },
		{ value: "year", label: `${year}-001` },
		{ value: "dash", label: `${p}-${year}-0001` },
		{ value: "client", label: `EX-01/${String(year % 100).padStart(2, "0")} · per client, yearly` },
		{ value: "custom", label: "Custom" },
	] as const;
}

export function detectFormat(n: Numbering | undefined): Format {
	if (!n?.pattern) return "";
	for (const [name, f] of Object.entries(FORMATS)) {
		// No padding and `seq_padding = 0` mean the same.
		if (
			f.pattern === n.pattern &&
			(n.seq_padding || undefined) === f.padding &&
			(n.scope === "client") === !!f.perClient
		)
			return name as Format;
	}
	return "custom";
}

export function toDraft(identity: Identity): Draft {
	const base = copy(identity);
	return {
		base,
		name: base.name ?? "",
		display_name: base.display_name ?? "",
		country: base.country ?? "",
		address: (base.address ?? []).join("\n"),
		email: base.email ?? "",
		default_currency: base.default_currency ?? "",
		paper: base.paper?.trim() || DEFAULT_PAPER,
		signature_text: base.signature_text ?? "",
		ids: copy(base.ids ?? []),
		payment_accounts: copy(base.payment_accounts ?? []).map((a) => ({
			...a,
			currencies: a.currencies ?? [],
			fields: a.fields ?? [],
		})),
		custom: copy(base.custom ?? []),
		prefix: base.numbering?.prefix ?? "",
		format: detectFormat(base.numbering),
		pattern: base.numbering?.pattern ?? "",
		reset: base.numbering?.reset ?? "",
		tax: base.tax ?? "",
		taxAbroad: base.tax_abroad ?? "",
		limits: (base.tax_thresholds ?? []).map(limitDraft),
	};
}

export function fromDraft(d: Draft): Identity {
	const out: Identity = { ...copy(d.base), name: d.name.trim() };
	put(out, "display_name", d.display_name);
	put(out, "country", d.country);
	put(out, "email", d.email);
	put(out, "default_currency", d.default_currency);
	// A paper left as the file has it stays as written; A4 chosen is the default, so not written.
	if (d.paper !== (d.base.paper?.trim() || DEFAULT_PAPER)) {
		if (d.paper === DEFAULT_PAPER) delete out.paper;
		else out.paper = d.paper;
	}
	if (d.signature_text.trim()) out.signature_text = d.signature_text.replace(/\s+$/, "");
	else delete out.signature_text;
	putList(out, "address", lines(d.address));
	putList(out, "ids", d.ids.filter(filled).map(trimmed));

	const accounts = d.payment_accounts.map(({ currencies, fields, ...rest }) => {
		const a: PaymentAccount = { ...copy(rest) };
		putList(a, "currencies", currencies);
		putList(a, "fields", fields.filter(filled).map(trimmed));
		return a;
	});
	putList(out, "payment_accounts", accounts);

	// New fields get their placeholder key from the Rust side when saved (identities.rs).
	putList(out, "custom", customFields(d.custom));

	const n: Numbering = { ...copy(d.base.numbering ?? {}) };
	put(n, "prefix", d.prefix);
	put(n, "reset", d.reset);
	if (d.format === "custom") {
		put(n, "pattern", d.pattern);
		// Coming from a ready format: its padding has no field here, so it goes with it.
		if (detectFormat(d.base.numbering) !== "custom") delete n.seq_padding;
	} else if (d.format) {
		const f = FORMATS[d.format];
		n.pattern = f.pattern;
		if (f.padding) n.seq_padding = f.padding;
		else delete n.seq_padding;
		if (f.perClient) {
			n.scope = "client";
			n.reset = "yearly";
		} else if (n.scope === "client") delete n.scope;
	}
	if (Object.keys(n).length) out.numbering = n;
	else delete out.numbering;

	put(out, "tax", d.tax);
	put(out, "tax_abroad", d.taxAbroad);
	if (d.limits.length) out.tax_thresholds = d.limits.map(fromLimit);
	else delete out.tax_thresholds;
	return out;
}

export const ACCOUNT_PRESETS = [
	{ value: "iban", label: "IBAN / SWIFT", fields: ["Bank", "IBAN", "SWIFT"], currencies: [] },
	{
		value: "usd-wire",
		label: "USD wire",
		fields: ["Bank", "Account number", "Routing number (ABA)", "SWIFT", "Intermediary bank"],
		currencies: ["USD"],
	},
	{ value: "custom", label: "Custom", fields: [], currencies: [] },
] as const;

/** The currencies for which account `index` is the one new invoices use (first listed wins). */
export function usedFor(accounts: { currencies?: string[] }[], index: number): string[] {
	const earlier = new Set(accounts.slice(0, index).flatMap((a) => a.currencies ?? []));
	return (accounts[index]?.currencies ?? []).filter((c) => !earlier.has(c));
}
