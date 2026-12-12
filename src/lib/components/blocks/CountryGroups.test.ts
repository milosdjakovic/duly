import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		loadCountryGroups: vi.fn(),
		saveCountryGroup: vi.fn(),
		deleteCountryGroup: vi.fn(),
		countryGroupPresets: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import CountryGroups from "./CountryGroups.svelte";
import Harness from "./test/Harness.svelte";

const save = () => screen.getByRole("button", { name: "Save" });
const show = () => render(Harness, { props: { screen: CountryGroups } });

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	api.commands.loadCountryGroups.mockResolvedValue({
		groups: { dach: ["DE", "AT"] },
		revision: "r1",
	});
	api.commands.countryGroupPresets.mockResolvedValue([
		{ name: "eu", label: "EU member states", countries: ["AT", "BE"] },
	]);
	api.commands.saveCountryGroup.mockResolvedValue({ result: "done", revision: "r2" });
});

describe("Country groups", () => {
	// scenario: INV-08
	it("adds the EU preset as a group I can check before saving", async () => {
		show();
		const list = await screen.findByRole("list", { name: "Country groups" });
		expect(within(list).getByText("2 countries: DE, AT")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Add EU member states" }));
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("eu");
		await fireEvent.click(save());
		expect(api.commands.saveCountryGroup).toHaveBeenCalledWith("eu", ["AT", "BE"], "r1");
	});

	it("adds a group of my own, counting a code still being typed", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add group" }));
		expect(document.activeElement).toBe(screen.getByLabelText("Name"));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "balkans" } });
		await fireEvent.input(screen.getByLabelText("Countries"), { target: { value: "RS" } });
		await fireEvent.click(save());
		expect(api.commands.saveCountryGroup).toHaveBeenCalledWith("balkans", ["RS"], "r1");
	});

	it("refuses a name that's taken, and shows Rust's reason for a bad one", async () => {
		api.commands.saveCountryGroup.mockRejectedValue({
			kind: "invalid",
			path: "vault.toml",
			message: "A group's name is lowercase letters, digits and dashes, like eu or west-balkans.",
		});
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add group" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "dach" } });
		await fireEvent.click(save());
		expect(screen.getByText("There is already a group named dach.")).toBeTruthy();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Bad Name" } });
		await fireEvent.click(save());
		expect(await screen.findByText(/lowercase letters, digits and dashes, like eu/)).toBeTruthy();
	});

	it("doesn't replace a group of the same name written elsewhere meanwhile", async () => {
		api.commands.saveCountryGroup.mockResolvedValueOnce({ result: "changed_on_disk" });
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add group" }));
		api.commands.loadCountryGroups.mockResolvedValue({
			groups: { dach: ["DE"], balkans: ["RS"] },
			revision: "r9",
		});
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "balkans" } });
		await fireEvent.click(save());
		expect(await screen.findByText("There is already a group named balkans.")).toBeTruthy();
		expect(api.commands.saveCountryGroup).toHaveBeenCalledTimes(1);
	});

	it("keeps a group a block's rules name", async () => {
		api.commands.deleteCountryGroup.mockResolvedValue({
			result: "in_use",
			paths: ["blocks/dach-note.toml"],
		});
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit dach" }));
		await fireEvent.click(screen.getByRole("button", { name: "Delete group" }));
		await fireEvent.click(screen.getByRole("button", { name: "Delete" }));
		expect(await screen.findByText("blocks/dach-note.toml")).toBeTruthy();
	});
});
