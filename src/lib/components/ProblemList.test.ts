import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import ProblemList from "./ProblemList.svelte";

afterEach(cleanup);

describe("ProblemList", () => {
	// scenario: SETUP-10
	it("lists each unreadable file with its line and error", () => {
		render(ProblemList, {
			props: {
				problems: [
					{ path: "clients/bad.toml", message: "string values must be quoted", line: 2 },
					{ path: "invoices/x.toml", message: "invalid table header", line: null },
				],
			},
		});
		expect(screen.getByRole("heading", { name: "2 files can't be read" })).toBeTruthy();
		const items = [...screen.getByRole("list").querySelectorAll("li")].map((li) =>
			li.textContent?.replace(/\s+/g, " ").trim(),
		);
		expect(items).toEqual([
			"clients/bad.toml, line 2: string values must be quoted",
			"invoices/x.toml: invalid table header",
		]);
		expect(screen.getByText(/The app doesn't change these files/)).toBeTruthy();
	});

	it("shows nothing when every file is readable", () => {
		const { container } = render(ProblemList, { props: { problems: [] } });
		expect(container.textContent?.trim()).toBe("");
	});
});
