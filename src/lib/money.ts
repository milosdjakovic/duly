// Money in the UI: amounts arrive from Rust as integer minor units plus a currency, and go back
// the same way. The one place that turns them into text and back (src/AGENTS.md).

/**
 * Currencies whose minor unit isn't 2 digits, from ISO 4217 (decision 0009). Not the browser's
 * currency data, which differs (HUF, IDR…) and varies by engine. Same table as Rust's
 * `money::NOT_TWO`; a Rust test checks they agree.
 */
const NOT_TWO: Record<string, number> = {
	BHD: 3,
	BIF: 0,
	CLF: 4,
	CLP: 0,
	DJF: 0,
	GNF: 0,
	IQD: 3,
	ISK: 0,
	JOD: 3,
	JPY: 0,
	KMF: 0,
	KRW: 0,
	KWD: 3,
	LYD: 3,
	OMR: 3,
	PYG: 0,
	RWF: 0,
	TND: 3,
	UGX: 0,
	UYI: 0,
	UYW: 4,
	VND: 0,
	VUV: 0,
	XAF: 0,
	XOF: 0,
	XPF: 0,
};

/** Digits after the decimal point for a currency: 2 for EUR, 0 for JPY, 3 for KWD. */
export function minorDigits(currency: string | null | undefined): number {
	return NOT_TWO[(currency ?? "").toUpperCase()] ?? 2;
}

/** "1,234.50 EUR" (no currency: just the number). */
export function formatMoney(minor: number, currency?: string | null): string {
	const digits = minorDigits(currency);
	const text = (minor / 10 ** digits).toLocaleString("en", {
		minimumFractionDigits: digits,
		maximumFractionDigits: digits,
	});
	return currency ? `${text} ${currency}` : text;
}

/** The amount as typed in a field: "1234.5", no thousands separators. "" for none. */
export function moneyInput(minor: number | null | undefined, currency?: string | null): string {
	if (minor == null) return "";
	const digits = minorDigits(currency);
	return (minor / 10 ** digits).toFixed(digits);
}

/**
 * What the user typed, in minor units: "1,234.5" EUR → 123450, "1500" JPY → 1500. `null` for an
 * empty field, `undefined` when it isn't an amount (letters, too many decimals, negative). A comma
 * followed by exactly one or two digits at the end is a decimal comma ("12,50").
 */
export function parseMoney(text: string, currency?: string | null): number | null | undefined {
	let t = text.trim().replace(/[\s ']/g, "");
	if (t === "") return null;
	const digits = minorDigits(currency);
	if (/^\d+,\d{1,2}$/.test(t)) t = t.replace(",", ".");
	t = t.replace(/,/g, "");
	const match = /^(\d+)(?:\.(\d*))?$/.exec(t);
	if (!match) return undefined;
	const fraction = match[2] ?? "";
	if (fraction.length > digits) return undefined;
	const whole = Number(match[1]) * 10 ** digits + Number(fraction.padEnd(digits, "0") || 0);
	return Number.isSafeInteger(whole) ? whole : undefined;
}
