// The year chart's numbers: which months to show, how tall each bar is, and the words for a month.
import type { YearTotals } from "$lib/api";

export const MONTHS = [
	"January",
	"February",
	"March",
	"April",
	"May",
	"June",
	"July",
	"August",
	"September",
	"October",
	"November",
	"December",
];

/** Months to show: January to this month in the current year, the whole year otherwise. */
export function monthsShown(year: number, today: string): number {
	const [y, m] = today.split("-").map(Number);
	return y === year ? m : 12;
}

/** Each bar's height as a share of the tallest one (0 to 1); all 0 when nothing happened. */
export function heights(t: YearTotals, months: number): { billed: number; received: number }[] {
	const { billed, received } = byMonth(t, months);
	const top = Math.max(0, ...billed, ...received);
	return billed.map((b, i) => ({
		billed: top ? b / top : 0,
		received: top ? received[i] / top : 0,
	}));
}

/** Billed and received per shown month, in minor units. */
export function byMonth(t: YearTotals, months: number): { billed: number[]; received: number[] } {
	const clean = (list: (number | null)[]) => list.slice(0, months).map((n) => n ?? 0);
	return { billed: clean(t.billed_by_month), received: clean(t.received_by_month) };
}
