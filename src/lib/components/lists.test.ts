import { beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	commands: {
		listInvoices: vi.fn(),
		listClients: vi.fn(),
		listServices: vi.fn(),
		listSchedules: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));
import { forgetLists, lastList, listsFor, warmLists } from "./lists";

beforeEach(() => {
	forgetLists();
	vi.clearAllMocks();
	api.commands.listInvoices.mockResolvedValue([{ path: "i" }]);
	api.commands.listClients.mockResolvedValue([{ slug: "c" }]);
	api.commands.listServices.mockResolvedValue({ cards: [{ slug: "s" }] });
	api.commands.listSchedules.mockResolvedValue([{ slug: "w" }]);
});

describe("lists", () => {
	// scenario: NAV-19
	it("fetches the lists ahead, so the first visit to a section draws at once", async () => {
		listsFor("/v");
		await warmLists();
		expect(lastList.invoices).toEqual([{ path: "i" }]);
		expect(lastList.clients).toEqual([{ slug: "c" }]);
		expect(lastList.services).toEqual([{ slug: "s" }]);
		expect(lastList.schedules).toEqual([{ slug: "w" }]);
	});

	it("leaves a list a section has already fetched, and drops one from another vault", async () => {
		listsFor("/v");
		lastList.invoices = [];
		const asked = warmLists();
		listsFor("/other");
		await asked;
		expect(api.commands.listInvoices).not.toHaveBeenCalled();
		expect(lastList.clients).toBeNull();
	});
});
