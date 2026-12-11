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
	ids?: Labeled[];
	numbering?: Numbering;
	payment_accounts?: PaymentAccount[];
	custom?: CustomField[];
	tax?: string;
	tax_abroad?: string;
	tax_threshold?: Threshold;
	[extra: string]: unknown;
};
export type Threshold = {
	amount?: number;
	currency?: string;
	window?: string;
	months?: number;
	[extra: string]: unknown;
};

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
	/** A VAT registration threshold is watched. */
	watch: boolean;
	/** The amount as typed, in `thresholdCurrency`. */
	thresholdAmount: string;
	thresholdCurrency: string;
	/** `rolling` | `calendar-year` | something typed by hand (kept). */
	thresholdWindow: string;
	thresholdMonths: string;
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
		watch: base.tax_threshold != null,
		thresholdAmount: moneyInput(base.tax_threshold?.amount, base.tax_threshold?.currency),
		thresholdCurrency: base.tax_threshold?.currency ?? "",
		thresholdWindow: base.tax_threshold?.window ?? "",
		thresholdMonths: base.tax_threshold?.months == null ? "" : String(base.tax_threshold.months),
	};
}

export function fromDraft(d: Draft): Identity {
	const out: Identity = { ...copy(d.base), name: d.name.trim() };
	put(out, "display_name", d.display_name);
	put(out, "country", d.country);
	put(out, "email", d.email);
	put(out, "default_currency", d.default_currency);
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
	if (d.watch) {
		const t: Threshold = copy(d.base.tax_threshold ?? {});
		const amount = parseMoney(d.thresholdAmount, d.thresholdCurrency);
		if (amount != null) t.amount = amount;
		else if (amount === null) delete t.amount;
		put(t, "currency", d.thresholdCurrency);
		put(t, "window", d.thresholdWindow);
		// Months belong to a rolling window; a window typed in the file keeps its months.
		const months = d.thresholdMonths.trim();
		if (d.thresholdWindow === "calendar-year" || months === "") delete t.months;
		else if (/^[1-9]\d*$/.test(months)) t.months = Number(months);
		out.tax_threshold = t;
	} else {
		delete out.tax_threshold;
	}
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
