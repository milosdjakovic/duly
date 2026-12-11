import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Switch from "./Switch.svelte";

afterEach(cleanup);

describe("Switch", () => {
	it("is a named switch, described by its note, that turns on and off", async () => {
		const onchange = vi.fn();
		render(Switch, { props: { label: "MCP server", description: "Lets agents look things up.", onchange } });
		const sw = screen.getByRole("switch", { name: "MCP server" });
		expect(sw.getAttribute("aria-checked")).toBe("false");
		expect(document.getElementById(sw.getAttribute("aria-describedby")!)?.textContent).toBe(
			"Lets agents look things up.",
		);
		await fireEvent.click(sw);
		expect(onchange).toHaveBeenCalledWith(true);
		expect(sw.getAttribute("aria-checked")).toBe("true");
	});

	it("can't be changed while disabled", () => {
		render(Switch, { props: { label: "Ask first", checked: true, disabled: true } });
		expect(screen.getByRole("switch", { name: "Ask first" }).hasAttribute("disabled")).toBe(true);
	});

	it("has a glass knob", () => {
		render(Switch, { props: { label: "On" } });
		const knob = document.querySelector("[data-slot=switch-thumb]")!;
		expect(knob.className).toContain("surface-item");
		expect(knob.className).toContain("glass-rim");
	});
});
