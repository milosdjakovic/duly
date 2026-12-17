import { cleanup, fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		emailAccounts: vi.fn(),
		emailPresets: vi.fn(),
		saveEmailAccount: vi.fn(),
		deleteEmailAccount: vi.fn(),
		sendTestEmail: vi.fn(),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import EmailSettings from "./EmailSettings.svelte";
import Harness from "../blocks/test/Harness.svelte";

const show = () => render(Harness, { props: { screen: EmailSettings } });
const save = () => screen.getByRole("button", { name: "Save" });
const type = (label: string, value: string) =>
	fireEvent.input(screen.getByLabelText(label), { target: { value } });

const WORK = {
	id: "work-gmail",
	name: "Work Gmail",
	email: "me@example.com",
	host: "smtp.gmail.com",
	port: 587,
	security: "starttls",
};

afterEach(cleanup);
beforeEach(() => {
	vi.clearAllMocks();
	api.commands.emailAccounts.mockResolvedValue({ accounts: [], revision: "r1" });
	api.commands.emailPresets.mockResolvedValue([
		{
			id: "gmail",
			label: "Gmail",
			host: "smtp.gmail.com",
			port: 587,
			security: "starttls",
			help: "Use an app password.",
		},
		{ id: "other", label: "Other", host: "", port: 587, security: "starttls", help: "" },
	]);
	api.commands.saveEmailAccount.mockResolvedValue({
		result: "done",
		id: "work-gmail",
		revision: "r2",
	});
});

describe("Email accounts", () => {
	// scenario: MAIL-01
	it("adds a Gmail account from its preset; the password goes only to the save call", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add account" }));
		await fireEvent.click(screen.getByLabelText("Provider"));
		await fireEvent.pointerUp(await screen.findByRole("option", { name: "Gmail" }), {
			pointerType: "mouse",
		});
		expect((screen.getByLabelText("Server") as HTMLInputElement).value).toBe("smtp.gmail.com");
		expect((screen.getByLabelText("Port") as HTMLInputElement).value).toBe("587");
		expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Gmail");
		expect(screen.getByText(/Use an app password/)).toBeTruthy();
		await type("Name", "Work Gmail");
		await type("Your email address", "me@example.com");
		await type("Password", "abcd efgh");
		api.commands.emailAccounts.mockResolvedValue({
			accounts: [{ account: WORK, has_password: true }],
			revision: "r2",
		});
		await fireEvent.click(save());
		expect(api.commands.saveEmailAccount).toHaveBeenCalledWith(
			null,
			expect.objectContaining({
				name: "Work Gmail",
				email: "me@example.com",
				host: "smtp.gmail.com",
				port: 587,
				security: "starttls",
			}),
			"abcd efgh",
			"r1",
		);
		// Saved: the field is empty again and says the keychain has it.
		await screen.findByText("Saved.");
		const password = screen.getByLabelText("Password") as HTMLInputElement;
		expect(password.value).toBe("");
		expect(password.placeholder).toBe("Saved in the keychain");
	});

	it("keeps the saved password when I change something else", async () => {
		api.commands.emailAccounts.mockResolvedValue({
			accounts: [{ account: WORK, has_password: true }],
			revision: "r1",
		});
		show();
		const list = await screen.findByRole("list", { name: "Email accounts" });
		expect(within(list).getByText("me@example.com, smtp.gmail.com")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Edit Work Gmail" }));
		await type("Sender name", "Acme Studio");
		await fireEvent.click(save());
		expect(api.commands.saveEmailAccount).toHaveBeenCalledWith(
			"work-gmail",
			expect.objectContaining({ from_name: "Acme Studio" }),
			null,
			"r1",
		);
	});

	// scenario: MAIL-02
	it("sends a test email and shows the server's reason when it fails", async () => {
		api.commands.emailAccounts.mockResolvedValue({
			accounts: [{ account: WORK, has_password: false }],
			revision: "r1",
		});
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Work Gmail" }));
		api.commands.sendTestEmail.mockResolvedValueOnce(null);
		await fireEvent.click(screen.getByRole("button", { name: "Send a test email" }));
		expect(api.commands.sendTestEmail).toHaveBeenCalledWith("work-gmail");
		expect(await screen.findByText(/A test email went to me@example.com/)).toBeTruthy();
		api.commands.sendTestEmail.mockRejectedValueOnce({
			kind: "email",
			message: "smtp.gmail.com didn't accept the user name and password.",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Send a test email" }));
		expect(await screen.findByRole("alert")).toBeTruthy();
		expect(screen.getByRole("alert").textContent).toContain("didn't accept");
	});

	// scenario: MAIL-17
	it("saves a copy to Sent with its server, port and folder, only when asked", async () => {
		api.commands.emailAccounts.mockResolvedValue({
			accounts: [{ account: WORK, has_password: true }],
			revision: "r1",
		});
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Edit Work Gmail" }));
		expect(screen.queryByLabelText("IMAP server")).toBeNull();
		await fireEvent.click(screen.getByLabelText("Save a copy in my Sent folder"));
		await type("IMAP server", "mail.example.com");
		await type("IMAP port", "143");
		await type("Sent folder", "Poslato");
		await fireEvent.click(save());
		expect(api.commands.saveEmailAccount).toHaveBeenCalledWith(
			"work-gmail",
			expect.objectContaining({
				save_to_sent: true,
				imap_host: "mail.example.com",
				imap_port: 143,
				sent_folder: "Poslato",
			}),
			null,
			"r1",
		);
	});

	// scenario: MAIL-19
	it("says Gmail keeps its own copy in Sent", async () => {
		api.commands.emailPresets.mockResolvedValue([
			{ id: "gmail", label: "Gmail", host: "smtp.gmail.com", port: 587, security: "starttls", help: "", saves_sent: true },
			{ id: "other", label: "Other", host: "", port: 587, security: "starttls", help: "", saves_sent: false },
		]);
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add account" }));
		await fireEvent.click(screen.getByLabelText("Provider"));
		await fireEvent.pointerUp(await screen.findByRole("option", { name: "Gmail" }), {
			pointerType: "mouse",
		});
		expect(screen.getByText(/Gmail already puts what it sends in Sent/)).toBeTruthy();
		expect(
			(screen.getByLabelText("Save a copy in my Sent folder") as HTMLButtonElement).getAttribute(
				"aria-checked",
			),
		).toBe("false");
	});
});
