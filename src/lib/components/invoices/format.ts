// How invoice values read on screen.

export const STATUS: Record<string, string> = {
	draft: "Draft",
	// Numbered but not marked sent (decision 0023): only from earlier versions, imports, hand edits.
	issued: "Not sent",
	sent: "Sent",
	partially_paid: "Partially paid",
	paid: "Paid",
	cancelled: "Cancelled",
	// A quote's answers (#7).
	accepted: "Accepted",
	declined: "Declined",
	invoiced: "Invoiced",
};

/** "8 Dec 2026" from "2026-12-08"; anything else as it is. */
export function formatDate(iso: string): string {
	const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso.trim());
	if (!m) return iso;
	const d = new Date(Date.UTC(+m[1], +m[2] - 1, +m[3]));
	return d.toLocaleDateString("en-GB", {
		day: "numeric",
		month: "short",
		year: "numeric",
		timeZone: "UTC",
	});
}

/** "16 Nov to 20 Nov 2026": a period, its year once when both days share it. */
export function rangeText(start: string, end: string): string {
	const a = formatDate(start);
	const b = formatDate(end);
	const year = / (\d{4})$/;
	const [ya, yb] = [year.exec(a)?.[1], year.exec(b)?.[1]];
	return ya && ya === yb ? `${a.replace(year, "")} to ${b}` : `${a} to ${b}`;
}

/** "20 %" from 2000 basis points. */
export function percent(bp: number): string {
	return `${(bp / 100).toLocaleString("en", { maximumFractionDigits: 2 })} %`;
}

/** A quantity as typed: "7.5" → 7.5, "7,5" → 7.5; null when empty, undefined when not a number. */
export function parseQuantity(text: string): number | null | undefined {
	const t = text.trim().replace(",", ".");
	if (t === "") return null;
	if (!/^-?\d+(\.\d{1,3})?$/.test(t)) return undefined;
	return Number(t);
}

/** Today on this computer, "2026-12-09". */
export function localToday(now = new Date()): string {
	const pad = (n: number) => String(n).padStart(2, "0");
	return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

/** The status as shown: Overdue when it is late and not paid. */
export function statusLabel(status: string, overdue: boolean): string {
	return overdue ? "Overdue" : (STATUS[status] ?? status);
}
