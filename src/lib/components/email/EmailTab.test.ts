// Settings → Email: the sending accounts and the email templates, one tab with two sections.
import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		loadTax: vi.fn(async () => ({ file: {}, revision: "none" })),
		taxPresets: vi.fn(async () => ({ codes: [], threshold: null })),
		clientOptions: vi.fn(async () => ({ companies: [], default_company: null })),
		emailAccounts: vi.fn(async () => ({
			accounts: [
				{
					account: {
						id: "work",
						name: "Work",
						email: "me@example.com",
						host: "smtp.example.com",
						port: 587,
						security: "starttls",
					},
					has_password: true,
				},
			],
			revision: "r1",
		})),
		emailPresets: vi.fn(async () => []),
		emailTemplates: vi.fn(async () => [
			{
				name: "default",
				title: "Invoice email",
				subject: "Invoice {{invoice.number}}",
				body: "Hello",
				built_in: true,
				in_vault: false,
				problem: null,
				used_by: [],
			},
		]),
		emailTemplatePreview: vi.fn(async () => ({
			subject: "Invoice",
			html: "<p>Hello</p>",
			warnings: [],
			invoice: null,
		})),
		placeholders: vi.fn(async () => []),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import Harness from "../test/SettingsHarness.svelte";

afterEach(cleanup);
beforeEach(() => vi.clearAllMocks());

const openEmail = async () => {
	render(Harness);
	await fireEvent.click(screen.getByRole("tab", { name: "Email" }));
};

describe("Settings → Email", () => {
	// scenario: MAIL-16
	it("holds the accounts and the templates, with no tab of their own for templates", async () => {
		await openEmail();
		expect(screen.queryByRole("tab", { name: "Email templates" })).toBeNull();
		const accounts = await screen.findByRole("region", { name: "Accounts" });
		const templates = screen.getByRole("region", { name: "Templates" });
		expect(await within(accounts).findByRole("button", { name: "Edit Work" })).toBeTruthy();
		expect(await within(templates).findByRole("button", { name: "Edit Invoice email" })).toBeTruthy();
	});

	// scenario: MAIL-16
	it("gives the tab to what is being edited, and Back brings both sections again", async () => {
		await openEmail();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Invoice email" }));
		expect(await screen.findByRole("button", { name: "Back to email templates" })).toBeTruthy();
		expect(screen.queryByRole("region", { name: "Accounts" })).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Back to email templates" }));
		expect(await screen.findByRole("region", { name: "Accounts" })).toBeTruthy();
		expect(screen.getByRole("region", { name: "Templates" })).toBeTruthy();
	});

	// scenario: MAIL-16
	it("asks about an unsaved template before leaving the tab", async () => {
		await openEmail();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Invoice email" }));
		await fireEvent.input(await screen.findByLabelText("Subject"), { target: { value: "Changed" } });
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		expect(await screen.findByText("Save changes to this template?")).toBeTruthy();
	});

	// scenario: MAIL-16
	it("asks about an unsaved account before leaving the tab", async () => {
		await openEmail();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Work" }));
		await fireEvent.input(await screen.findByLabelText("Name"), { target: { value: "Home" } });
		await fireEvent.click(screen.getByRole("tab", { name: "Tax" }));
		expect(await screen.findByText("Save changes to this account?")).toBeTruthy();
	});
});
