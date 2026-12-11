import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import Textarea from "./Textarea.svelte";

afterEach(cleanup);

describe("Textarea", () => {
	it("is labelled, shows its description and takes several lines", async () => {
		render(Textarea, { label: "Address", description: "One line per row.", value: "Street 1" });
		const box = screen.getByLabelText("Address") as HTMLTextAreaElement;
		expect(box.value).toBe("Street 1");
		expect(screen.getByText("One line per row.").id).toBe(box.getAttribute("aria-describedby"));
		await fireEvent.input(box, { target: { value: "Street 1\nCity" } });
		expect(box.value).toBe("Street 1\nCity");
	});

	it("shows an error instead of the description", () => {
		render(Textarea, { label: "Note", description: "Optional.", error: "Too long." });
		expect(screen.getByLabelText("Note").getAttribute("aria-invalid")).toBe("true");
		expect(screen.queryByText("Optional.")).toBeNull();
		expect(screen.getByText("Too long.")).toBeTruthy();
	});
});
