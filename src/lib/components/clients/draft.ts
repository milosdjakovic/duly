// The client form's working copy. Like the company draft (companies/draft.ts), it keeps the
// client as read (`base`), so keys the app doesn't edit yet ([pdf], [email]…) and unknown
// keys inside the tables it does edit survive. Empty values are dropped on the way back.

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

type Table = { [extra: string]: unknown };
export type Contacts = Table & { to?: string[]; cc?: string[]; bcc?: string[] };
export type Client = Table & {
	name: string;
	country?: string;
	address?: string[];
	ids?: Labeled[];
	identity?: string;
	currency?: string;
	tax?: string;
	language?: string;
	date_format?: string;
	number_format?: string;
	notes?: string;
	blocks?: string[];
	exclude_blocks?: string[];
	tags?: string[];
	contacts?: Contacts;
	numbering?: Table & { prefix?: string; scope?: string };
	terms?: Table & { type?: string; days?: number };
	custom?: CustomField[];
};

export type Draft = {
	base: Client;
	name: string;
	country: string;
	address: string;
	ids: Labeled[];
	/** Company folder name; "" = the default company. */
	identity: string;
	/** "" = the company's default currency. */
	currency: string;
	tags: string[];
	to: string[];
	cc: string[];
	bcc: string[];
	/** Payment days as typed; "" = my default. */
	days: string;
	/** Their own invoice counter (`[numbering] scope = "client"`). */
	ownNumbers: boolean;
	prefix: string;
	notes: string;
	/** Tax code id; "" = automatic. */
	tax: string;
	/** What they receive (#10); "" = the vault's. */
	language: string;
	dateFormat: string;
	numberFormat: string;
	/** Blocks on their invoices besides the automatic ones; automatic ones left out. */
	blocks: string[];
	exclude: string[];
	custom: CustomField[];
};

export function toDraft(client: Client): Draft {
	const base = copy(client);
	return {
		base,
		name: base.name ?? "",
		country: base.country ?? "",
		address: (base.address ?? []).join("\n"),
		ids: copy(base.ids ?? []),
		identity: base.identity ?? "",
		currency: base.currency ?? "",
		tags: [...(base.tags ?? [])],
		to: [...(base.contacts?.to ?? [])],
		cc: [...(base.contacts?.cc ?? [])],
		bcc: [...(base.contacts?.bcc ?? [])],
		days: base.terms?.days == null ? "" : String(base.terms.days),
		ownNumbers: base.numbering?.scope === "client",
		prefix: base.numbering?.prefix ?? "",
		notes: base.notes ?? "",
		tax: base.tax ?? "",
		language: base.language ?? "",
		dateFormat: base.date_format ?? "",
		numberFormat: base.number_format ?? "",
		blocks: [...(base.blocks ?? [])],
		exclude: [...(base.exclude_blocks ?? [])],
		custom: copy(base.custom ?? []),
	};
}

/** Whether anything under "Invoice settings for this client" differs from the defaults. */
export const hasSettings = (d: Draft) =>
	d.days.trim() !== "" ||
	d.ownNumbers ||
	d.notes.trim() !== "" ||
	d.tax !== "" ||
	[d.language, d.dateFormat, d.numberFormat].some((v) => v.trim() !== "");

export function fromDraft(d: Draft): Client {
	const out: Client = { ...copy(d.base), name: d.name.trim() };
	put(out, "country", d.country);
	putList(out, "address", lines(d.address));
	putList(out, "ids", d.ids.filter(filled).map(trimmed));
	put(out, "identity", d.identity);
	put(out, "currency", d.currency);
	put(out, "tax", d.tax);
	put(out, "language", d.language);
	put(out, "date_format", d.dateFormat);
	put(out, "number_format", d.numberFormat);
	putList(out, "tags", d.tags);
	putList(out, "blocks", d.blocks);
	putList(out, "exclude_blocks", d.exclude);
	if (d.notes.trim()) out.notes = d.notes.replace(/\s+$/, "");
	else delete out.notes;

	const contacts: Contacts = copy(d.base.contacts ?? {});
	putList(contacts, "to", d.to);
	putList(contacts, "cc", d.cc);
	putList(contacts, "bcc", d.bcc);
	if (Object.keys(contacts).length) out.contacts = contacts;
	else delete out.contacts;

	const numbering = copy(d.base.numbering ?? {});
	if (d.ownNumbers) {
		numbering.scope = "client";
		put(numbering, "prefix", d.prefix);
	} else if (numbering.scope === "client") {
		// The prefix only means something with their own counter.
		delete numbering.scope;
		delete numbering.prefix;
	}
	if (Object.keys(numbering).length) out.numbering = numbering;
	else delete out.numbering;

	// Days untouched: the terms stay exactly as written.
	if (d.days.trim() === toDraft(d.base).days) {
		if (d.base.terms) out.terms = copy(d.base.terms);
		else delete out.terms;
		putList(out, "custom", customFields(d.custom));
		return out;
	}
	const terms = copy(d.base.terms ?? {});
	const days = Number.parseInt(d.days, 10);
	if (d.days.trim() !== "" && Number.isFinite(days) && days >= 0) {
		terms.type ??= "net";
		terms.days = days;
	} else {
		delete terms.days;
	}
	// Plain "net" with no days says nothing: my defaults apply.
	const said = Object.keys(terms).filter((k) => !(k === "type" && terms.type === "net"));
	if (said.length) out.terms = terms;
	else delete out.terms;

	putList(out, "custom", customFields(d.custom));
	return out;
}
