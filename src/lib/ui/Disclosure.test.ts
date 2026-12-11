import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import Disclosure from "./Disclosure.svelte";

afterEach(cleanup);

const children = createRawSnippet(() => ({ render: () => "<p>Inside</p>" }));

describe("Disclosure", () => {
	it("is closed until its summary is clicked", async () => {
		render(Disclosure, { props: { summary: "Advanced", children } });
		const details = document.querySelector("details")!;
		expect(details.open).toBe(false);
		await fireEvent.click(screen.getByText("Advanced"));
		expect(details.open).toBe(true);
	});

	it("can start open", () => {
		render(Disclosure, { props: { summary: "Advanced", open: true, children } });
		expect(document.querySelector("details")!.open).toBe(true);
	});
});
