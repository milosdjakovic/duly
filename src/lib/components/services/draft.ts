// One service's working copy, with its client prices. Like the other drafts it keeps what was
// read (`base`), so keys the app doesn't edit survive on the service and on each price.

import { moneyInput, parseMoney } from "$lib/money";
import { copy, put } from "../record/fields";

type Table = { [extra: string]: unknown };
export type Service = Table & {
	slug: string;
	name: string;
	description?: string;
	unit?: string;
	rate?: number;
	currency?: string;
	tax?: string;
};
export type ClientRate = Table & {
	client: string;
	service: string;
	rate?: number;
	currency?: string;
};

export type PriceDraft = { base: ClientRate; client: string; rate: string; currency: string };
export type Draft = {
	base: Service;
	name: string;
	description: string;
	unit: string;
	/** As typed, in `currency`. */
	rate: string;
	/** "" = the invoice's currency. */
	currency: string;
	/** "" = automatic. */
	tax: string;
	prices: PriceDraft[];
};

/** Units offered; anything else can be typed. */
export const UNITS = ["hour", "day", "week", "month", "item", "fixed"];

export function toDraft(service: Service, prices: ClientRate[]): Draft {
	const base = copy(service);
	return {
		base,
		name: base.name ?? "",
		description: base.description ?? "",
		unit: base.unit ?? "",
		rate: moneyInput(base.rate, base.currency),
		currency: base.currency ?? "",
		tax: base.tax ?? "",
		prices: copy(prices).map((p) => ({
			base: p,
			client: p.client,
			// A price without its own currency is in the service's.
			rate: moneyInput(p.rate, p.currency ?? base.currency),
			currency: p.currency ?? "",
		})),
	};
}

/** The price's currency: its own, else the service's. */
export const priceCurrency = (d: Draft, p: PriceDraft) => p.currency || d.currency;

export function fromDraft(d: Draft): { service: Service; prices: ClientRate[] } {
	const service: Service = { ...copy(d.base), name: d.name.trim() };
	if (d.description.trim()) service.description = d.description.replace(/\s+$/, "");
	else delete service.description;
	put(service, "unit", d.unit);
	put(service, "currency", d.currency);
	put(service, "tax", d.tax);
	const rate = parseMoney(d.rate, d.currency);
	if (rate != null) service.rate = rate;
	else if (rate === null) delete service.rate;

	const prices = d.prices
		.filter((p) => p.client)
		.map((p) => {
			const out: ClientRate = { ...copy(p.base), client: p.client, service: d.base.slug };
			put(out, "currency", p.currency);
			const r = parseMoney(p.rate, priceCurrency(d, p));
			if (r != null) out.rate = r;
			else if (r === null) delete out.rate;
			return out;
		});
	return { service, prices };
}

/**
 * What's wrong with the amounts, as the form shows it under each field; nothing is saved while
 * any is set. A rate needs a currency: minor units only mean something in one (decision 0009).
 */
export function badAmounts(d: Draft): { rate: string; prices: Record<number, string> } {
	const problem = (text: string, currency: string) => {
		const minor = parseMoney(text, currency);
		if (minor === undefined) return "Enter an amount, like 300 or 1250.50.";
		if (minor !== null && !currency) return "Choose the currency of this rate.";
		return "";
	};
	const prices: Record<number, string> = {};
	d.prices.forEach((p, i) => {
		const text = problem(p.rate, priceCurrency(d, p));
		if (text) prices[i] = text;
	});
	return { rate: problem(d.rate, d.currency), prices };
}
