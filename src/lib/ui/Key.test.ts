import { cleanup, render } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import Key from "./Key.svelte";

afterEach(cleanup);

describe("Key", () => {
	it("is one keycap with the key in it", () => {
		const children = createRawSnippet(() => ({ render: () => "<span>⌘</span>" }));
		const { container } = render(Key, { props: { children, class: "ml-1" } });
		const cap = container.querySelector("kbd")!;
		expect(cap.textContent).toBe("⌘");
		expect(cap.className).toContain("ml-1");
		expect(cap.querySelector("kbd")).toBeNull();
	});
});
