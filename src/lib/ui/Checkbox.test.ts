import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import Checkbox from "./Checkbox.svelte";

afterEach(cleanup);

describe("Checkbox", () => {
	it("toggles from its label and reports the new state", async () => {
		const onchange = vi.fn();
		render(Checkbox, { label: "EUR", onchange });
		const box = screen.getByRole("checkbox", { name: "EUR" });
		expect(box.getAttribute("aria-checked")).toBe("false");
		await fireEvent.click(screen.getByText("EUR"));
		expect(box.getAttribute("aria-checked")).toBe("true");
		expect(onchange).toHaveBeenLastCalledWith(true);
	});
});
