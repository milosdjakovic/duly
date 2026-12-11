import { describe, expect, it } from "vitest";
import { formatMoney, minorDigits, moneyInput, parseMoney } from "./money";

describe("money", () => {
	// scenario: SERVICE-07
	it("turns what's typed into whole minor units of the currency", () => {
		expect(parseMoney("1,234.5", "EUR")).toBe(123450);
		expect(parseMoney("300", "EUR")).toBe(30000);
		expect(parseMoney("12,50", "EUR")).toBe(1250);
		expect(parseMoney(" 8 000 000 ", "RSD")).toBe(800000000);
		expect(parseMoney("1500", "JPY")).toBe(1500);
		expect(parseMoney("1.234", "KWD")).toBe(1234);
		expect(parseMoney("", "EUR")).toBeNull();
		expect(parseMoney("1.234", "EUR")).toBeUndefined();
		expect(parseMoney("1.5", "JPY")).toBeUndefined();
		expect(parseMoney("-5", "EUR")).toBeUndefined();
		expect(parseMoney("abc", "EUR")).toBeUndefined();
	});

	it("shows minor units as an amount", () => {
		expect(minorDigits("EUR")).toBe(2);
		expect(minorDigits("JPY")).toBe(0);
		expect(minorDigits("XYZ1")).toBe(2);
		// ISO 4217, not the browser's own data (which says 0 for these).
		expect(minorDigits("HUF")).toBe(2);
		expect(minorDigits("IDR")).toBe(2);
		expect(minorDigits("KWD")).toBe(3);
		expect(parseMoney("1500", "HUF")).toBe(150000);
		expect(formatMoney(123450, "EUR")).toBe("1,234.50 EUR");
		expect(formatMoney(1500, "JPY")).toBe("1,500 JPY");
		expect(formatMoney(30000)).toBe("300.00");
		expect(moneyInput(123450, "EUR")).toBe("1234.50");
		expect(moneyInput(null, "EUR")).toBe("");
		expect(parseMoney(moneyInput(800000000, "RSD"), "RSD")).toBe(800000000);
	});
});
