// One tax code's working copy. Like the other drafts it keeps the code as read (`base`), so keys
// the app doesn't edit (e.g. `when.identities`, rule keys of later features) survive a save.

import { copy } from "../record/fields";

type Table = { [extra: string]: unknown };
export type TaxWhen = Table & {
	countries?: string[];
	not_countries?: string[];
	identities?: string[];
};
export type TaxCode = Table & {
	id: string;
	label: string;
	category: string;
	rate_bp?: number | null;
	exemption_code?: string | null;
	note?: string | null;
	source?: string | null;
	counts_toward_threshold?: boolean | null;
	when?: TaxWhen | null;
};
export type TaxFile = Table & { default?: string | null; codes?: TaxCode[] };

export type CodeDraft = {
	base: TaxCode;
	label: string;
	category: string;
	/** Percent as typed, e.g. "20" or "8.5". */
	rate: string;
	note: string;
	exemption: string;
	source: string;
	counts: boolean;
	countries: string[];
	notCountries: string[];
};

/** EN 16931 categories, in the words the form uses. */
export const CATEGORIES = [
	{ value: "S", label: "S · Standard or reduced rate" },
	{ value: "Z", label: "Z · Zero rated" },
	{ value: "E", label: "E · Exempt" },
	{ value: "AE", label: "AE · Reverse charge" },
	{ value: "K", label: "K · Intra-EU supply" },
	{ value: "G", label: "G · Export outside the EU" },
	{ value: "O", label: "O · Outside the scope of VAT" },
	{ value: "L", label: "L · Canary Islands" },
	{ value: "M", label: "M · Ceuta and Melilla" },
];

/** "20 %" from 2000 basis points. */
export function percent(bp: number | null | undefined): string {
	return `${((bp ?? 0) / 100).toLocaleString("en", { maximumFractionDigits: 2 })} %`;
}

/** Basis points from "20", "8.5" or "8,5"; `null` for empty, `undefined` for not a rate. */
export function parsePercent(text: string): number | null | undefined {
	const t = text.trim().replace("%", "").trim().replace(",", ".");
	if (t === "") return null;
	if (!/^\d+(\.\d{0,2})?$/.test(t)) return undefined;
	const bp = Math.round(Number(t) * 100);
	return bp <= 10000 ? bp : undefined;
}

export function toDraft(code: TaxCode): CodeDraft {
	const base = copy(code);
	return {
		base,
		label: base.label ?? "",
		category: base.category ?? "",
		rate: base.rate_bp == null ? "" : String(base.rate_bp / 100),
		note: base.note ?? "",
		exemption: base.exemption_code ?? "",
		source: base.source ?? "",
		counts: base.counts_toward_threshold !== false,
		countries: [...(base.when?.countries ?? [])],
		notCountries: [...(base.when?.not_countries ?? [])],
	};
}

export function fromDraft(d: CodeDraft): TaxCode {
	const out: TaxCode = { ...copy(d.base), label: d.label.trim(), category: d.category };
	const bp = parsePercent(d.rate);
	if (bp != null) out.rate_bp = bp;
	else if (d.rate.trim() === "") delete out.rate_bp;
	const text = (key: "note" | "exemption_code" | "source", value: string) => {
		if (value.trim()) out[key] = key === "note" ? value.replace(/\s+$/, "") : value.trim();
		else delete out[key];
	};
	text("note", d.note);
	text("exemption_code", d.exemption);
	text("source", d.source);
	// Counted is the default: written only when it isn't, or when the file already said so.
	if (!d.counts) out.counts_toward_threshold = false;
	else if (d.base.counts_toward_threshold != null) out.counts_toward_threshold = true;
	else delete out.counts_toward_threshold;

	const when: TaxWhen = copy(d.base.when ?? {});
	const codes = (list: string[]) => list.map((c) => c.trim().toUpperCase()).filter(Boolean);
	if (d.countries.length) when.countries = codes(d.countries);
	else delete when.countries;
	if (d.notCountries.length) when.not_countries = codes(d.notCountries);
	else delete when.not_countries;
	if (Object.keys(when).length) out.when = when;
	else delete out.when;
	return out;
}

/** A blank code for the form; Rust gives it an id from its label on save. */
export const blankCode = (): TaxCode => ({ id: "", label: "", category: "S" });
