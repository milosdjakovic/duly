import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import MorphText from "./MorphText.svelte";

afterEach(cleanup);

describe("MorphText", () => {
	it("swaps in new words, hides the old ones from the name at once, and animates its width", async () => {
		const { rerender, container } = render(MorphText, { props: { text: "New client" } });
		const box = container.firstElementChild as HTMLElement;
		expect(box.textContent?.trim()).toBe("New client");
		expect(box.className).toContain("transition-[width]");
		const before = box.firstElementChild as HTMLElement;
		await rerender({ text: "Save" });
		expect(before.getAttribute("aria-hidden")).toBe("true");
		expect(await screen.findByText("Save")).not.toBe(before);
	});
});
