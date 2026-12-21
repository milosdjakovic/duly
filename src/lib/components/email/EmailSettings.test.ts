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
		signInEmail: vi.fn(),
		cancelEmailSignIn: vi.fn(async () => null),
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
		{
			id: "google",
			label: "Google, signed in",
			host: "",
			port: 0,
			security: "",
			help: "Sign in with your Google account.",
			saves_sent: true,
			provider: "google",
		},
		{
			id: "microsoft",
			label: "Microsoft, signed in",
			host: "",
			port: 0,
			security: "",
			help: "Sign in with your Microsoft account.",
			saves_sent: true,
			provider: "microsoft",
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

	const provider = async (name: string) => {
		await fireEvent.click(screen.getByLabelText("Provider"));
		await fireEvent.pointerUp(await screen.findByRole("option", { name }), { pointerType: "mouse" });
	};

	// scenario: MAIL-20
	it("signs in with Google instead of a password, and saves the account", async () => {
		api.commands.signInEmail.mockResolvedValue("me@gmail.com");
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add account" }));
		await provider("Google, signed in");
		for (const gone of ["Password", "Server", "Port", "Save a copy in my Sent folder"])
			expect(screen.queryByLabelText(gone)).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Sign in with Google" }));
		expect(api.commands.signInEmail).toHaveBeenCalledWith("google", null, null, null);
		expect(await screen.findByText("Signed in as me@gmail.com.")).toBeTruthy();
		expect((screen.getByLabelText("Your email address") as HTMLInputElement).value).toBe("me@gmail.com");
		expect(screen.getByRole("button", { name: "Sign in again with Google" })).toBeTruthy();
		await fireEvent.click(save());
		expect(api.commands.saveEmailAccount).toHaveBeenCalledWith(
			null,
			expect.objectContaining({
				name: "Google, signed in",
				email: "me@gmail.com",
				provider: "google",
				username: "me@gmail.com",
				client_id: null,
				save_to_sent: false,
			}),
			null,
			"r1",
		);
	});

	// scenario: MAIL-20
	it("says why a sign-in didn't finish", async () => {
		api.commands.signInEmail.mockRejectedValue("Google sign-in was cancelled: Duly wasn't allowed to send.");
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add account" }));
		await provider("Google, signed in");
		await fireEvent.click(screen.getByRole("button", { name: "Sign in with Google" }));
		expect((await screen.findByRole("alert")).textContent).toContain("wasn't allowed to send");
	});

	// scenario: MAIL-23
	it("signs in through my own client ID, its secret going only to the keychain", async () => {
		api.commands.signInEmail.mockResolvedValue("me@outlook.com");
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Add account" }));
		await provider("Microsoft, signed in");
		await fireEvent.click(screen.getByText("Your own client ID"));
		await type("Client ID", "abc-123");
		// Microsoft's clients need no secret.
		expect(screen.queryByLabelText("Client secret")).toBeNull();
		await fireEvent.click(screen.getByRole("button", { name: "Sign in with Microsoft" }));
		expect(api.commands.signInEmail).toHaveBeenCalledWith("microsoft", "abc-123", null, null);
		await screen.findByText("Signed in as me@outlook.com.");
		await provider("Google, signed in");
		await type("Client secret", "GOCSPX-x");
		await fireEvent.click(save());
		expect(api.commands.saveEmailAccount).toHaveBeenCalledWith(
			null,
			expect.objectContaining({ provider: "google", client_id: "abc-123" }),
			"GOCSPX-x",
			"r1",
		);
	});

	// scenario: MAIL-21
	it("lists a signed-in account by its provider, and its test email goes through it", async () => {
		const signed = {
			id: "work",
			name: "Work",
			email: "me@gmail.com",
			host: "",
			port: 0,
			security: "",
			provider: "google",
			username: null,
		};
		api.commands.emailAccounts.mockResolvedValue({
			accounts: [{ account: signed, has_password: true }],
			revision: "r1",
		});
		api.commands.sendTestEmail.mockResolvedValue(null);
		show();
		expect(await screen.findByText("me@gmail.com, signed in with Google")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Edit Work" }));
		expect(screen.getByText("Signed in as me@gmail.com.")).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Send a test email" }));
		expect(
			await screen.findByText("A test email went to me@gmail.com through Gmail, which keeps it in Sent. Check that it arrived."),
		).toBeTruthy();
	});
});
