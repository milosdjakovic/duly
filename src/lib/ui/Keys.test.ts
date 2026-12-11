import { cleanup, render } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import Keys from "./Keys.svelte";

afterEach(cleanup);

const caps = (shortcut: string) =>
	[...render(Keys, { props: { shortcut } }).container.querySelectorAll("kbd kbd")].map(
		(k) => k.textContent,
	);

describe("Keys", () => {
	it("shows each key of a shortcut as its own keycap", () => {
		expect(caps("⌘4")).toEqual(["⌘", "4"]);
		expect(caps("⌃⌘S")).toEqual(["⌃", "⌘", "S"]);
		expect(caps("⌘,")).toEqual(["⌘", ","]);
		expect(caps("⌘[")).toEqual(["⌘", "["]);
	});

	it("reads as the whole shortcut, with tight caps (no wide letter spacing)", () => {
		const { container } = render(Keys, { props: { shortcut: "⌘K" } });
		const outer = container.querySelector("kbd")!;
		expect(outer.getAttribute("aria-label")).toBe("⌘K");
		expect(outer.className).not.toContain("tracking-widest");
	});
});
