import { cleanup, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import ButtonGroup from "./ButtonGroup.svelte";

afterEach(cleanup);

describe("ButtonGroup", () => {
	it("holds its buttons in one named group", () => {
		const children = createRawSnippet(() => ({
			render: () => "<span><button>Back</button><button>Forward</button></span>",
		}));
		render(ButtonGroup, { props: { label: "History", children } });
		const group = screen.getByRole("group", { name: "History" });
		expect(group.querySelectorAll("button")).toHaveLength(2);
	});
});
