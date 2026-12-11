// One block's working copy. Like the other drafts it keeps the block as read (`base`), so keys
// the form doesn't show (`when.identities`, `when.clients`, `when.kinds`, unknown keys) survive.

import { copy } from "../record/fields";

type Table = { [extra: string]: unknown };
export type BlockField = Table & { key?: string | null; label: string; value: string };
export type BlockWhen = Table & {
	country_groups?: string[];
	countries?: string[];
	not_countries?: string[];
	currencies?: string[];
	identities?: string[];
	clients?: string[];
	tags?: string[];
	kinds?: string[];
};
export type Block = Table & {
	title: string;
	heading?: string | null;
	placement?: string | null;
	order?: number | null;
	auto?: boolean | null;
	text?: string | null;
	fields?: BlockField[];
	source?: string | null;
	when?: BlockWhen | null;
};

export type BlockDraft = {
	base: Block;
	title: string;
	heading: string;
	placement: string;
	/** As typed: a whole number, or empty. */
	order: string;
	auto: boolean;
	text: string;
	source: string;
	fields: BlockField[];
	groups: string[];
	countries: string[];
	notCountries: string[];
	currencies: string[];
	tags: string[];
};

/** Where a block prints, in print order (Rust: `model::PLACEMENTS`). */
export const PLACEMENTS = [
	{ value: "from", label: "Under your company's details" },
	{ value: "to", label: "Under the client's details" },
	{ value: "before_lines", label: "Before the lines" },
	{ value: "after_lines", label: "After the lines" },
	{ value: "payment", label: "With the payment details" },
	{ value: "footer", label: "In the footer" },
];

export const placementLabel = (p: string | null | undefined) =>
	PLACEMENTS.find((x) => x.value === (p || "after_lines"))?.label ?? p ?? "";

const list = (v: string[] | undefined) => [...(v ?? [])];

export function toDraft(block: Block): BlockDraft {
	const base = copy(block);
	const w = base.when ?? {};
	return {
		base,
		title: base.title ?? "",
		heading: base.heading ?? "",
		placement: base.placement || "after_lines",
		order: base.order == null ? "" : String(base.order),
		auto: base.auto === true,
		text: base.text ?? "",
		source: base.source ?? "",
		fields: copy(base.fields ?? []),
		groups: list(w.country_groups),
		countries: list(w.countries),
		notCountries: list(w.not_countries),
		currencies: list(w.currencies),
		tags: list(w.tags),
	};
}

/** `null` for empty, `undefined` when it isn't a whole number. */
export function parseOrder(text: string): number | null | undefined {
	const t = text.trim();
	if (t === "") return null;
	return /^-?\d{1,6}$/.test(t) ? Number(t) : undefined;
}

export function fromDraft(d: BlockDraft): Block {
	const out: Block = { ...copy(d.base), title: d.title.trim() };
	const text = (key: "heading" | "text" | "source", value: string) => {
		const v = key === "text" ? value.replace(/\s+$/, "") : value.trim();
		if (v) out[key] = v;
		else delete out[key];
	};
	text("heading", d.heading);
	text("text", d.text);
	text("source", d.source);
	// After the lines is the default: written only when the file said so or it's something else.
	if (d.placement !== "after_lines" || d.base.placement) out.placement = d.placement;
	else delete out.placement;
	const order = parseOrder(d.order);
	if (order != null) out.order = order;
	else if (d.order.trim() === "") delete out.order;
	if (d.auto) out.auto = true;
	else if (d.base.auto != null) out.auto = false;
	else delete out.auto;
	const fields = d.fields
		.map((f) => ({ ...f, label: f.label.trim(), value: f.value.trim() }))
		.filter((f) => f.label || f.value);
	if (fields.length) out.fields = fields;
	else delete out.fields;

	const when: BlockWhen = copy(d.base.when ?? {});
	const put = (key: keyof BlockWhen & string, values: string[], upper: boolean) => {
		const v = values.map((x) => (upper ? x.trim().toUpperCase() : x.trim())).filter(Boolean);
		if (v.length) when[key] = v;
		else delete when[key];
	};
	put("country_groups", d.groups, false);
	put("countries", d.countries, true);
	put("not_countries", d.notCountries, true);
	put("currencies", d.currencies, true);
	put("tags", d.tags, false);
	if (Object.keys(when).length) out.when = when;
	else delete out.when;
	return out;
}

export const blankBlock = (): Block => ({ title: "" });

/** "Automatic for clients in eu", "When a client lists it"… for the list. */
export function ruleSummary(block: Block): string {
	if (block.auto !== true) return "When a client lists it";
	const w = block.when ?? {};
	const parts: string[] = [];
	if (w.country_groups?.length) parts.push(`clients in ${w.country_groups.join(", ")}`);
	if (w.countries?.length) parts.push(`clients in ${w.countries.join(", ")}`);
	if (w.not_countries?.length) parts.push(`clients outside ${w.not_countries.join(", ")}`);
	if (w.currencies?.length) parts.push(`invoices in ${w.currencies.join(", ")}`);
	if (w.tags?.length) parts.push(`tagged ${w.tags.join(", ")}`);
	const others = ["identities", "clients", "kinds"].some((k) => (w[k] as unknown[])?.length);
	if (others) parts.push("more rules");
	return parts.length ? `Automatic: ${parts.join(" · ")}` : "Automatic: every invoice";
}
