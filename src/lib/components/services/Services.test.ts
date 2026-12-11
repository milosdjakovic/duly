import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	changed: null as ((paths: string[]) => void) | null,
	onVaultChanged: (fn: (paths: string[]) => void) => {
		api.changed = fn;
		return () => {};
	},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		listServices: vi.fn(),
		loadService: vi.fn(),
		saveService: vi.fn(),
		deleteService: vi.fn(),
		listClients: vi.fn(),
		loadTax: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import { helpText } from "../record/help";
import Harness from "./test/Harness.svelte";

const DEV = {
	slug: "dev",
	name: "Software Development",
	unit: "week",
	rate: 30000,
	currency: "EUR",
};
const card = { ...DEV, client_prices: 1 };
const PRICE = { client: "example", service: "dev", rate: 25000, note: "kept" };
const tick = () => new Promise((r) => setTimeout(r, 0));
const save = () => screen.getByRole("button", { name: "Save" });
const saved = { result: "saved", slug: "dev", revision: "r2" };

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	localStorage.clear();
	api.commands.listClients.mockResolvedValue([
		{
			slug: "example",
			name: "Example Ltd",
			country: null,
			currency: null,
			tags: [],
			problem: null,
		},
	]);
	api.commands.loadTax.mockResolvedValue({ file: {}, revision: "none" });
});

async function openDev(service: object = DEV, prices: object[] = [PRICE]) {
	api.commands.listServices.mockResolvedValue({ cards: [card], revision: "r1" });
	api.commands.loadService.mockResolvedValue({ slug: "dev", service, prices, revision: "r1" });
	render(Harness);
	await fireEvent.click(await screen.findByRole("button", { name: "Edit Software Development" }));
	await screen.findByRole("heading", { name: "Software Development", level: 2 });
	await tick();
}

describe("Services", () => {
	// scenario: SERVICE-01
	it("explains services and offers to add the first one", async () => {
		api.commands.listServices.mockResolvedValue({ cards: [], revision: "none" });
		render(Harness);
		expect(await screen.findByText("No services yet.")).toBeTruthy();
		expect(await helpText("About services")).toContain("A service is something you invoice for");
		expect(screen.getByRole("button", { name: "New service" })).toBeTruthy();
	});

	it("lists services with their price, and finds them by name", async () => {
		api.commands.listServices.mockResolvedValue({
			cards: [
				card,
				{ slug: "x", name: "Consulting", unit: null, rate: null, currency: null, client_prices: 0 },
			],
			revision: "r1",
		});
		render(Harness);
		const list = await screen.findByRole("list", { name: "Services" });
		expect(list.textContent).toContain("300.00 EUR per week");
		expect(list.textContent).toContain("1 client has their own price");
		// Finding one is the command palette's job (⌘O).
		expect(screen.queryByLabelText("Search services")).toBeNull();
		expect(screen.queryByRole("searchbox")).toBeNull();
	});

	// scenario: SERVICE-02
	it("adds a service with only a name, against the file's revision", async () => {
		api.commands.listServices.mockResolvedValue({ cards: [], revision: "none" });
		api.commands.loadService.mockResolvedValue({
			slug: "consulting",
			service: { slug: "consulting", name: "Consulting" },
			prices: [],
			revision: "r2",
		});
		api.commands.saveService.mockResolvedValue({ ...saved, slug: "consulting" });
		render(Harness);
		await fireEvent.click(await screen.findByRole("button", { name: "New service" }));
		expect(document.activeElement).toBe(screen.getByLabelText("Name"));
		await fireEvent.click(save());
		expect(await screen.findByText("A service needs a name.")).toBeTruthy();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Consulting" } });
		await fireEvent.click(save());
		expect(api.commands.saveService).toHaveBeenCalledWith(
			null,
			{ slug: "", name: "Consulting" },
			[],
			"none",
		);
	});

	// scenario: SERVICE-06
	it("adds and removes a client's own price, keeping what the form doesn't show", async () => {
		await openDev();
		await fireEvent.input(
			within(screen.getByRole("group", { name: "Client price 1" })).getByLabelText("Their rate"),
			{ target: { value: "260" } },
		);
		api.commands.saveService.mockResolvedValue(saved);
		await fireEvent.click(save());
		expect(api.commands.saveService.mock.calls[0][2]).toEqual([{ ...PRICE, rate: 26000 }]);

		await fireEvent.click(screen.getByRole("button", { name: "Remove client price 1" }));
		await fireEvent.click(save());
		expect(api.commands.saveService.mock.calls[1][2]).toEqual([]);
	});

	// scenario: SERVICE-07
	it("saves rates as whole cents and refuses what isn't an amount", async () => {
		await openDev();
		expect((screen.getByLabelText("Rate") as HTMLInputElement).value).toBe("300.00");
		await fireEvent.input(screen.getByLabelText("Rate"), { target: { value: "3OO" } });
		await fireEvent.click(save());
		expect(await screen.findByText("Enter an amount, like 300 or 1250.50.")).toBeTruthy();
		expect(api.commands.saveService).not.toHaveBeenCalled();
		await fireEvent.input(screen.getByLabelText("Rate"), { target: { value: "1,234.5" } });
		api.commands.saveService.mockResolvedValue(saved);
		await fireEvent.click(save());
		expect(api.commands.saveService.mock.calls[0][1].rate).toBe(123450);
	});

	// scenario: SERVICE-07
	it("asks for the currency a rate is in", async () => {
		await openDev({ slug: "dev", name: "Software Development" }, []);
		await fireEvent.input(screen.getByLabelText("Rate"), { target: { value: "300" } });
		await fireEvent.click(save());
		expect(await screen.findByText("Choose the currency of this rate.")).toBeTruthy();
		expect(api.commands.saveService).not.toHaveBeenCalled();
	});

	// scenario: SERVICE-08
	it("lists the schedules that use a service instead of deleting it", async () => {
		await openDev();
		api.commands.deleteService.mockResolvedValue({
			result: "in_use",
			schedules: ["schedules/example.toml"],
		});
		await fireEvent.click(screen.getByRole("button", { name: "Delete service" }));
		await fireEvent.click(await screen.findByRole("button", { name: "Delete" }));
		expect(api.commands.deleteService).toHaveBeenCalledWith("dev", "r1");
		expect(await screen.findByText("schedules/example.toml")).toBeTruthy();
	});

	// scenario: SERVICE-11
	it("asks before leaving with unsaved changes", async () => {
		await openDev();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Dev" } });
		await fireEvent.click(screen.getByRole("button", { name: "Back" }));
		expect(await screen.findByText("Save changes to this service?")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Dev");
	});

	// scenario: SERVICE-11
	it("saves into the new version when the file changed, if I choose to", async () => {
		await openDev();
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Dev" } });
		api.commands.saveService.mockResolvedValueOnce({ result: "changed_on_disk" });
		await fireEvent.click(save());
		expect(await screen.findByText("services.toml changed elsewhere")).toBeTruthy();
		api.commands.listServices.mockResolvedValue({ cards: [card], revision: "r9" });
		api.commands.saveService.mockResolvedValue(saved);
		await fireEvent.click(screen.getByRole("button", { name: "Overwrite with mine" }));
		expect(api.commands.saveService.mock.calls[1][3]).toBe("r9");
	});

	// scenario: SERVICE-11
	it("reloads an untouched service when the file changes outside", async () => {
		await openDev();
		api.commands.loadService.mockResolvedValue({
			slug: "dev",
			service: { ...DEV, rate: 35000 },
			prices: [],
			revision: "r3",
		});
		api.changed?.(["services.toml"]);
		expect(await screen.findByText("Updated from the file.")).toBeTruthy();
		expect((screen.getByLabelText("Rate") as HTMLInputElement).value).toBe("350.00");
	});
});
