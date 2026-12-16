import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import Loading from "./Loading.svelte";

afterEach(cleanup);

describe("Loading", () => {
	it("is a spinner centred over its box, named for screen readers, with no text", () => {
		render(Loading);
		const status = screen.getByRole("status", { name: "Loading" });
		expect(status.textContent?.trim()).toBe("");
		expect(status.className).toContain("absolute inset-0");
		expect(status.className).toContain("place-items-center");
		expect(status.className).toContain("appear-late");
		expect(status.querySelector("svg")?.getAttribute("class")).toContain("animate-spin");
	});

	it("can say what is being made, under the spinner", () => {
		render(Loading, { label: "Generating PDF" });
		const status = screen.getByRole("status", { name: "Generating PDF" });
		expect(status.textContent?.trim()).toBe("Generating PDF");
	});

	it("can show at once, fading in, instead of waiting", () => {
		render(Loading, { label: "Generating PDF", now: true });
		const status = screen.getByRole("status", { name: "Generating PDF" });
		expect(status.className).toContain("fade-in");
		expect(status.className).not.toContain("appear-late");
	});
});
