import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AgentsView } from "$lib/api";

const api = vi.hoisted(() => ({
	commands: {
		agentsSettings: vi.fn(),
		setAgentsEnabled: vi.fn(),
		setAgentVault: vi.fn(),
		installCommand: vi.fn(),
		connectAgent: vi.fn(),
		setAgentGuard: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import AgentsSettings from "./AgentsSettings.svelte";

const tick = () => new Promise((r) => setTimeout(r, 0));

function view(over: Partial<AgentsView> = {}): AgentsView {
	return {
		enabled: false,
		vaults: [{ path: "/Users/me/Invoices", name: "Invoices", access: "none" }],
		command: { state: "missing", path: "/Users/me/.local/bin/duly", on_path: true, version: "" },
		agents: [
			{ id: "claude", name: "Claude Code", file: "/Users/me/.claude.json", connected: false, guard: false, snippet: "{}" },
			{ id: "cursor", name: "Cursor", file: "/Users/me/.cursor/mcp.json", connected: true, guard: null, snippet: '{"mcpServers":{}}' },
		],
		activity: [],
		instructions: "Use these tools for everything.",
		import_guide: "# Importing past invoices",
		...over,
	};
}

afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe("Agents", () => {
	// scenario: AGENT-01
	it("is off until turned on, and vaults are chosen only then", async () => {
		api.commands.agentsSettings.mockResolvedValue(view());
		api.commands.setAgentsEnabled.mockResolvedValue(view({ enabled: true }));
		render(AgentsSettings);
		await tick();
		const box = screen.getByRole("switch", { name: "MCP server" });
		expect(box.getAttribute("aria-checked")).toBe("false");
		expect(screen.getByLabelText("Invoices").hasAttribute("disabled")).toBe(true);
		await fireEvent.click(box);
		await tick();
		expect(api.commands.setAgentsEnabled).toHaveBeenCalledWith(true);
		expect(screen.getByLabelText("Invoices").hasAttribute("disabled")).toBe(false);
	});

	// scenario: AGENT-04
	it("installs the command and connects an agent, showing their state", async () => {
		api.commands.agentsSettings.mockResolvedValue(view());
		api.commands.installCommand.mockResolvedValue(
			view({ command: { state: "installed", path: "/Users/me/.local/bin/duly", on_path: false, version: "" } }),
		);
		render(AgentsSettings);
		await tick();
		expect(screen.getByText(/Not installed/)).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Install the command" }));
		await tick();
		expect(api.commands.installCommand).toHaveBeenCalledWith(true);
		expect(screen.getByText(/isn't on your PATH/)).toBeTruthy();
		expect(screen.getByRole("button", { name: "Remove the command" })).toBeTruthy();

		api.commands.connectAgent.mockResolvedValue(view());
		await fireEvent.click(screen.getByRole("button", { name: "Connect Claude Code" }));
		await fireEvent.click(screen.getByRole("button", { name: "Disconnect Cursor" }));
		expect(api.commands.connectAgent.mock.calls).toEqual([
			["claude", true],
			["cursor", false],
		]);
		expect((screen.getByLabelText("For other agents") as HTMLTextAreaElement).value).toBe('{"mcpServers":{}}');
	});

	// scenario: AGENT-11
	it("shows a duly installed on its own, with its version, and offers no install over it", async () => {
		api.commands.agentsSettings.mockResolvedValue(
			view({ command: { state: "standalone", path: "/opt/homebrew/bin/duly", on_path: true, version: "0.2.0" } }),
		);
		render(AgentsSettings);
		await tick();
		expect(screen.getByText(/duly 0\.2\.0, installed on its own/)).toBeTruthy();
		expect(screen.getByText("/opt/homebrew/bin/duly")).toBeTruthy();
		expect(screen.queryByRole("button", { name: "Install the command" })).toBeNull();
		expect(screen.queryByRole("button", { name: "Remove the command" })).toBeNull();
	});

	// scenario: AGENT-02
	it("lists what agents did, refusals marked", async () => {
		api.commands.agentsSettings.mockResolvedValue(
			view({
				activity: [
					{ at: "2026-12-09T10:05:00+01:00", tool: "create_draft", vault: "/v", summary: "Prepared a draft for acme", ok: true },
					{ at: "2026-12-09T10:00:00+01:00", tool: "create_draft", vault: "/v", summary: "This vault is read only", ok: false },
				],
			}),
		);
		render(AgentsSettings);
		await tick();
		const items = screen.getByRole("list", { name: "Recent agent activity" }).querySelectorAll("li");
		expect(items[0].textContent).toContain("2026-12-09 10:05");
		expect(items[0].textContent).toContain("Prepared a draft for acme");
		expect(items[1].textContent).toContain("Refused: This vault is read only");
	});

	// scenario: AGENT-07
	it("lets agents edit a vault's files when I choose so", async () => {
		api.commands.agentsSettings.mockResolvedValue(view({ enabled: true }));
		api.commands.setAgentVault.mockResolvedValue(view({ enabled: true }));
		render(AgentsSettings);
		await tick();
		await fireEvent.click(screen.getByLabelText("Invoices"));
		const option = await screen.findByRole("option", { name: "Read, drafts and edit files" });
		await fireEvent.pointerUp(option, { pointerType: "mouse" });
		expect(api.commands.setAgentVault).toHaveBeenCalledWith("/Users/me/Invoices", "files");
	});

	// scenario: AGENT-08
	it("has a switch per connected agent that can be guarded, on as the agent says", async () => {
		const agents = (claudeGuard: boolean) => [
			{ id: "claude", name: "Claude Code", file: "/c", connected: true, guard: claudeGuard, snippet: "{}" },
			{ id: "codex", name: "Codex", file: "/x", connected: false, guard: false, snippet: "" },
			{ id: "cursor", name: "Cursor", file: "/u", connected: true, guard: null, snippet: "{}" },
		];
		api.commands.agentsSettings.mockResolvedValue(view({ agents: agents(true) }));
		api.commands.setAgentGuard.mockResolvedValue(view({ agents: agents(false) }));
		render(AgentsSettings);
		await tick();
		const box = screen.getByRole("switch", { name: "Ask before Claude Code edits vault files" });
		expect(box.getAttribute("aria-checked")).toBe("true");
		// Not connected, or an agent the app can't guard: no switch.
		expect(screen.queryByRole("switch", { name: /Codex edits/ })).toBeNull();
		expect(screen.queryByRole("switch", { name: /Cursor edits/ })).toBeNull();
		await fireEvent.click(box);
		await tick();
		expect(api.commands.setAgentGuard).toHaveBeenCalledWith("claude", false);
		expect(
			screen.getByRole("switch", { name: "Ask before Claude Code edits vault files" }).getAttribute("aria-checked"),
		).toBe("false");
	});

	it("keeps the command, the snippet for other agents and what agents are told under Advanced, closed", async () => {
		api.commands.agentsSettings.mockResolvedValue(view());
		render(AgentsSettings);
		await tick();
		const advanced = screen.getByText("Advanced").closest("details")!;
		expect(advanced.open).toBe(false);
		for (const inside of [
			screen.getByRole("button", { name: "Install the command" }),
			screen.getByLabelText("For other agents"),
			screen.getByLabelText("What agents are told"),
		])
			expect(advanced.contains(inside)).toBe(true);
		// The rest is plain: no paragraph of explanation above the switch.
		expect(screen.queryByText(/They're told to leave the vault's files alone/)).toBeNull();
	});

	// scenario: AGENT-05
	it("shows what agents are told", async () => {
		api.commands.agentsSettings.mockResolvedValue(view());
		render(AgentsSettings);
		await tick();
		const text = screen.getByLabelText("What agents are told") as HTMLTextAreaElement;
		expect(text.value).toBe("Use these tools for everything.");
		expect(text.hasAttribute("readonly")).toBe(true);
		// scenario: IMP-07
		const guide = screen.getByLabelText("How agents import") as HTMLTextAreaElement;
		expect(guide.value).toBe("# Importing past invoices");
		expect(guide.hasAttribute("readonly")).toBe(true);
	});
});
