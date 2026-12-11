import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import TagInput from "./TagInput.svelte";

afterEach(cleanup);

describe("TagInput", () => {
	it("adds what was typed on Enter or a comma, and on leaving the field", async () => {
		const onchange = vi.fn();
		render(TagInput, { props: { label: "To", type: "email", onchange } });
		const input = screen.getByLabelText("To") as HTMLInputElement;
		await fireEvent.input(input, { target: { value: "a@example.com" } });
		await fireEvent.keyDown(input, { key: "Enter" });
		expect(onchange).toHaveBeenLastCalledWith(["a@example.com"]);
		expect(input.value).toBe("");
		await fireEvent.input(input, { target: { value: "b@example.com" } });
		await fireEvent.keyDown(input, { key: "," });
		await fireEvent.input(input, { target: { value: "c@example.com" } });
		await fireEvent.blur(input);
		expect(onchange).toHaveBeenLastCalledWith(["a@example.com", "b@example.com", "c@example.com"]);
	});

	it("ignores duplicates and empty values, and splits a pasted list", async () => {
		const onchange = vi.fn();
		render(TagInput, { props: { label: "To", type: "email", values: ["a@x.com"], onchange } });
		const input = screen.getByLabelText("To");
		await fireEvent.paste(input, {
			clipboardData: { getData: () => "a@x.com, b@x.com;  c@x.com" },
		});
		expect(onchange).toHaveBeenLastCalledWith(["a@x.com", "b@x.com", "c@x.com"]);
	});

	it("removes a value with its button, or the last one with Backspace", async () => {
		const onchange = vi.fn();
		render(TagInput, { props: { label: "Tags", values: ["eu", "retainer", "vip"], onchange } });
		await fireEvent.click(screen.getByRole("button", { name: "Remove retainer from Tags" }));
		expect(onchange).toHaveBeenLastCalledWith(["eu", "vip"]);
		await fireEvent.keyDown(screen.getByLabelText("Tags"), { key: "Backspace" });
		expect(onchange).toHaveBeenLastCalledWith(["eu"]);
	});

	it("keeps spaces inside a tag", async () => {
		const onchange = vi.fn();
		render(TagInput, { props: { label: "Tags", onchange } });
		const input = screen.getByLabelText("Tags");
		await fireEvent.input(input, { target: { value: "long term" } });
		await fireEvent.keyDown(input, { key: "Enter" });
		expect(onchange).toHaveBeenLastCalledWith(["long term"]);
	});
});
