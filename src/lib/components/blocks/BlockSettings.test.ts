import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		listBlocks: vi.fn(),
		loadBlock: vi.fn(),
		saveBlock: vi.fn(),
		deleteBlock: vi.fn(),
		blockUses: vi.fn(),
		blockPresets: vi.fn(),
		loadCountryGroups: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import BlockSettings from "./BlockSettings.svelte";
import Harness from "./test/Harness.svelte";

const PURPOSE = {
	title: "Payment purpose code",
	placement: "payment",
	text: "For payments from abroad, please use this purpose code.",
	fields: [{ key: "purpose_code", label: "Purpose code", value: "" }],
	source: "preset",
};
const EU = {
	title: "Note for eu",
	auto: true,
	text: "EU text",
	when: { country_groups: ["eu"], clients: ["x"] },
	color: "kept",
};
const save = () => screen.getByRole("button", { name: "Save" });
const show = () => render(Harness, { props: { screen: BlockSettings } });

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	api.commands.blockPresets.mockResolvedValue([{ slug: "purpose-code", block: PURPOSE }]);
	api.commands.loadCountryGroups.mockResolvedValue({ groups: { eu: ["DE"] }, revision: "g1" });
	api.commands.listBlocks.mockResolvedValue([{ slug: "eu-note", block: EU, problem: null }]);
	api.commands.loadBlock.mockResolvedValue({ slug: "eu-note", block: EU, revision: "r1" });
	api.commands.saveBlock.mockResolvedValue({ result: "saved", slug: "eu-note", revision: "r2" });
});

describe("Invoice blocks", () => {
	it("lists blocks with where they print and when they're added", async () => {
		show();
		const list = await screen.findByRole("list", { name: "Invoice blocks" });
		expect(within(list).getByText("Note for eu")).toBeTruthy();
		expect(
			within(list).getByText("After the lines · Automatic: clients in eu · more rules"),
		).toBeTruthy();
	});

	// scenario: INV-09
	it("adds a copy of a preset when saved", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add block" }));
		await fireEvent.click(screen.getByRole("button", { name: "Add Payment purpose code" }));
		expect((screen.getByLabelText("Title") as HTMLInputElement).value).toBe("Payment purpose code");
		await fireEvent.input(screen.getByLabelText("Value 1"), { target: { value: "280" } });
		await fireEvent.click(save());
		expect(api.commands.saveBlock).toHaveBeenCalledWith(
			null,
			{ ...PURPOSE, fields: [{ key: "purpose_code", label: "Purpose code", value: "280" }] },
			null,
		);
	});

	it("edits a block, keeping what the form doesn't show", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Open Note for eu" }));
		await fireEvent.input(screen.getByLabelText("Text"), { target: { value: "New text" } });
		await fireEvent.click(save());
		expect(api.commands.saveBlock).toHaveBeenCalledWith(
			"eu-note",
			{ ...EU, text: "New text" },
			"r1",
		);
	});

	it("asks whose version stays when the file changed elsewhere", async () => {
		api.commands.saveBlock.mockResolvedValueOnce({ result: "changed_on_disk" });
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Open Note for eu" }));
		await fireEvent.input(screen.getByLabelText("Text"), { target: { value: "Mine" } });
		await fireEvent.click(save());
		await fireEvent.click(await screen.findByRole("button", { name: "Overwrite with mine" }));
		expect(api.commands.saveBlock).toHaveBeenLastCalledWith(
			"eu-note",
			{ ...EU, text: "Mine" },
			null,
		);
	});

	it("needs a title and a whole-number order", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add block" }));
		await fireEvent.click(screen.getByRole("button", { name: "Blank block" }));
		expect(document.activeElement).toBe(screen.getByLabelText("Title"));
		await fireEvent.input(screen.getByLabelText("Order"), { target: { value: "1.5" } });
		await fireEvent.click(save());
		expect(screen.getByText("A block needs a title.")).toBeTruthy();
		expect(screen.getByText("Enter a whole number, like 10.")).toBeTruthy();
		expect(api.commands.saveBlock).not.toHaveBeenCalled();
	});

	it("doesn't delete a block a client names", async () => {
		api.commands.blockUses.mockResolvedValue(["clients/example.toml"]);
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Open Note for eu" }));
		await fireEvent.click(screen.getByRole("button", { name: "Delete block" }));
		expect(await screen.findByText("clients/example.toml")).toBeTruthy();
		expect(api.commands.deleteBlock).not.toHaveBeenCalled();
	});

	it("turns rules off when the block isn't automatic", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Open Note for eu" }));
		expect(screen.getByLabelText("Client country is in group")).toBeTruthy();
		await fireEvent.click(screen.getByLabelText("Add it automatically"));
		expect(screen.queryByLabelText("Client country is in group")).toBeNull();
		await fireEvent.click(save());
		expect(api.commands.saveBlock).toHaveBeenCalledWith("eu-note", { ...EU, auto: false }, "r1");
	});
});
