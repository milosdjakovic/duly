import { describe, expect, it } from "vitest";
import { badRates, fromDraft, mondayOf, periodWord, toDraft } from "./draft";

describe("schedule drafts", () => {
	it("round-trips a schedule and keeps keys the form doesn't show", () => {
		const s = {
			client: "acme",
			active: true,
			cadence: "weekly",
			period_display: "workweek",
			starts_on: "2026-01-05",
			last_billed_until: "2026-09-04",
			mode: "draft",
			lines: [{ service: "dev", rate: 30000, internal: "x" }],
		};
		const d = toDraft(s, "EUR");
		expect(d.lines[0].rate).toBe("300.00");
		d.lines[0].rate = "350";
		const back = fromDraft(d, s, "EUR");
		expect(back).toMatchObject({
			mode: "draft",
			last_billed_until: "2026-09-04",
			lines: [{ service: "dev", rate: 35000, internal: "x" }],
		});
	});

	it("a schedule made on demand has no first day or week display", () => {
		const d = toDraft({ client: "a", active: true, cadence: "none", starts_on: "" });
		const back = fromDraft(d, { client: "a", active: true, cadence: "none", starts_on: "" });
		expect(back.starts_on).toBe("");
		expect(back.period_display).toBeUndefined();
	});

	it("names the period and finds the week's Monday", () => {
		expect(periodWord("weekly", 3)).toBe("weeks");
		expect(periodWord("monthly", 1)).toBe("month");
		expect(mondayOf("2026-12-09")).toBe("2026-12-07");
		expect(mondayOf("2026-12-13")).toBe("2026-12-07");
		expect(mondayOf("2026-12-07")).toBe("2026-12-07");
	});

	// scenario: SCHED-12
	it("keeps a quantity asked when billing", () => {
		const s = {
			client: "a",
			active: true,
			cadence: "weekly",
			starts_on: "2026-01-05",
			lines: [
				{ service: "x", quantity: "ask" as const },
				{ service: "y", quantity: 2 },
			],
		};
		const d = toDraft(s);
		expect(d.lines.map((l) => [l.ask, l.quantity])).toEqual([
			[true, ""],
			[false, "2"],
		]);
		expect(fromDraft(d, s).lines?.map((l) => l.quantity)).toEqual(["ask", 2]);
		d.lines[1].ask = true;
		expect(fromDraft(d, s).lines?.[1].quantity).toBe("ask");
	});

	it("flags a price it can't read", () => {
		const d = toDraft({ client: "a", active: true, cadence: "weekly", starts_on: "2026-01-05" });
		d.lines = [
			{ service: "", description: "", quantity: "", ask: false, rate: "12,50" },
			{ service: "", description: "", quantity: "", ask: false, rate: "abc" },
		];
		expect(badRates(d, "EUR")).toEqual([1]);
	});

	it("only a week reads Monday to Friday", () => {
		const s = { client: "a", active: true, cadence: "weekly", starts_on: "2026-01-05" };
		const d = toDraft(s);
		expect(fromDraft(d, s).period_display).toBe("workweek");
		d.cadence = "monthly";
		expect(fromDraft(d, s).period_display).toBeUndefined();
		d.cadence = "biweekly";
		d.workweek = false;
		expect(fromDraft(d, s).period_display).toBe("full");
	});
});
