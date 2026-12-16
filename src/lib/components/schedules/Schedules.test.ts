import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		listSchedules: vi.fn(),
		generateInvoices: vi.fn(),
		schedulePeriods: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import { helpText } from "../record/help";
import Schedules from "./Schedules.svelte";
import { forgetLists } from "../lists";

const tick = () => new Promise((r) => setTimeout(r, 0));
const week = (start: string, fri: string, sun: string) => ({
	start,
	end: sun,
	shown_start: start,
	shown_end: fri,
});
const card = {
	slug: "example-weekly",
	name: "Example Ltd, weekly",
	client: "example",
	client_name: "Example Ltd",
	cadence: "weekly",
	active: true,
	last_billed_until: "2026-09-04",
	to_bill: [
		week("2026-09-07", "2026-09-11", "2026-09-13"),
		week("2026-09-14", "2026-09-18", "2026-09-20"),
		week("2026-09-21", "2026-09-25", "2026-09-27"),
	],
	next: week("2026-09-07", "2026-09-11", "2026-09-13"),
	problem: null,
	asks: [] as string[],
};

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
	forgetLists();
});

describe("Schedules", () => {
	// scenario: NAV-19
	it("comes back at once with the list it showed last", async () => {
		api.commands.listSchedules.mockResolvedValue([card]);
		render(Schedules);
		await screen.findByText("Example Ltd, weekly");
		cleanup();
		api.commands.listSchedules.mockReturnValueOnce(new Promise(() => {}));
		render(Schedules);
		expect(screen.getByText("Example Ltd, weekly")).toBeTruthy();
		expect(screen.queryByRole("status")).toBeNull();
	});

	it("explains schedules behind the ? button and lists them all, with no search box", async () => {
		api.commands.listSchedules.mockResolvedValue([
			card,
			{ ...card, slug: "other", name: "Other monthly", client_name: "Other Inc", cadence: "monthly" },
		]);
		render(Schedules);
		await tick();
		expect(await helpText("About schedules")).toContain("A schedule is an invoice you make again and again");
		expect(screen.getByText("Other monthly")).toBeTruthy();
		expect(screen.getByText("Example Ltd, weekly")).toBeTruthy();
		// Finding one is the command palette's job (⌘O).
		expect(screen.queryByLabelText("Search schedules")).toBeNull();
		expect(screen.queryByRole("searchbox")).toBeNull();
	});

	// scenario: SCHED-08
	it("shows the weeks not billed yet and makes a draft for each one I keep ticked", async () => {
		api.commands.listSchedules.mockResolvedValue([card]);
		api.commands.generateInvoices.mockResolvedValue(["a", "b"]);
		render(Schedules);
		await tick();
		expect(screen.getByText("3 weeks to bill")).toBeTruthy();

		await fireEvent.click(screen.getByRole("button", { name: "Bill 3 weeks" }));
		const list = await screen.findByRole("list", { name: "Periods to bill" });
		const boxes = within(list).getAllByRole("checkbox");
		expect(boxes).toHaveLength(3);
		// Shown Monday to Friday.
		expect(within(list).getByText(/^7 Sept? 2026 to 11 Sept? 2026$/)).toBeTruthy();
		await fireEvent.click(boxes[1]);
		await fireEvent.click(screen.getByRole("button", { name: "Make 2 drafts" }));
		await tick();
		expect(api.commands.generateInvoices).toHaveBeenCalledWith(
			"example-weekly",
			["2026-09-07", "2026-09-21"],
			{},
		);
		expect(screen.getByText(/2 drafts made/)).toBeTruthy();
	});

	// scenario: SCHED-12
	it("asks the quantity of each period, and an empty one is left for the draft", async () => {
		api.commands.listSchedules.mockResolvedValue([{ ...card, asks: ["Consulting"] }]);
		api.commands.generateInvoices.mockResolvedValue(["a", "b", "c"]);
		render(Schedules);
		await tick();
		await fireEvent.click(screen.getByRole("button", { name: "Bill 3 weeks" }));
		const list = await screen.findByRole("list", { name: "Periods to bill" });
		const fields = within(list).getAllByRole("textbox", { name: /^Consulting, / });
		expect(fields).toHaveLength(3);
		await fireEvent.input(fields[0], { target: { value: "3,5" } });
		await fireEvent.input(fields[2], { target: { value: "2" } });
		await fireEvent.click(screen.getByRole("button", { name: "Make 3 drafts" }));
		await tick();
		expect(api.commands.generateInvoices).toHaveBeenCalledWith(
			"example-weekly",
			["2026-09-07", "2026-09-14", "2026-09-21"],
			{ "2026-09-07": [3.5], "2026-09-14": [null], "2026-09-21": [2] },
		);
	});

	it("makes the next one now through the same question when a quantity is asked", async () => {
		api.commands.listSchedules.mockResolvedValue([{ ...card, asks: ["Consulting"] }]);
		api.commands.generateInvoices.mockResolvedValue(["a"]);
		render(Schedules);
		await tick();
		const trigger = screen.getByRole("button", { name: "More for Example Ltd, weekly" });
		await fireEvent.pointerDown(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.pointerUp(trigger, { button: 0, pointerType: "mouse" });
		await fireEvent.click(await screen.findByRole("menuitem", { name: "Make the next one now" }));
		const list = await screen.findByRole("list", { name: "Periods to bill" });
		await fireEvent.input(within(list).getByRole("textbox"), { target: { value: "4" } });
		await fireEvent.click(screen.getByRole("button", { name: "Make 1 draft" }));
		await tick();
		expect(api.commands.generateInvoices).toHaveBeenCalledWith("example-weekly", ["2026-09-07"], {
			"2026-09-07": [4],
		});
	});
});
