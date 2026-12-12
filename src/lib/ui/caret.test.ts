import { afterEach, describe, expect, it, vi } from "vitest";
import { caretRect } from "./caret";

// jsdom lays nothing out: the copy's marker reports where its text would put it (8 px a
// character, 16 px a line, from 10, 20), and the fields report a fixed box.
function layout() {
	vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
		this: HTMLElement,
	) {
		if (this.tagName !== "SPAN") return new DOMRect(10, 20, 300, 100);
		const lines = (this.parentElement?.firstChild?.textContent ?? "").split("\n");
		return new DOMRect(10 + lines[lines.length - 1].length * 8, 20 + (lines.length - 1) * 16, 8, 16);
	});
}
afterEach(() => vi.restoreAllMocks());

describe("caretRect", () => {
	// scenario: PH-10
	it("is where the character falls in a textarea, line and column, less the scroll", () => {
		layout();
		const area = document.createElement("textarea");
		area.value = "Hello,\nDue on /";
		document.body.append(area);
		const at = caretRect(area, area.value.indexOf("/"));
		expect([at.x, at.y, at.height]).toEqual([10 + 7 * 8, 20 + 16, 16]);
		area.scrollTop = 10;
		expect(caretRect(area, area.value.indexOf("/")).y).toBe(20 + 16 - 10);
		expect(document.querySelectorAll("div").length).toBe(0);
		area.remove();
	});

	// scenario: PH-10
	it("in a one-line field, is as tall as the field", () => {
		layout();
		const input = document.createElement("input");
		input.value = "INV-/";
		document.body.append(input);
		const at = caretRect(input, 4);
		expect([at.x, at.y, at.height]).toEqual([10 + 4 * 8, 20, 100]);
		input.remove();
	});
});
