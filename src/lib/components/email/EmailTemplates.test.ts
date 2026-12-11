import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const api = vi.hoisted(() => ({
	onVaultChanged: () => () => {},
	onQuitRequested: () => () => {},
	commands: {
		setUnsaved: vi.fn(async () => null),
		quit: vi.fn(async () => null),
		emailTemplates: vi.fn(),
		saveEmailTemplate: vi.fn(async () => null),
		createEmailTemplate: vi.fn(),
		removeEmailTemplate: vi.fn(async () => null),
		emailTemplatePreview: vi.fn(),
		placeholders: vi.fn(async () => [
			{ key: "invoice.number", example: "EX-37/26", file_paths_only: false },
			{ key: "vault", example: "/Users/me/Invoices", file_paths_only: true },
		]),
	},
}));
vi.mock("$lib/api", async (importOriginal) => ({ ...(await importOriginal<object>()), ...api }));

import EmailTemplates from "./EmailTemplates.svelte";
import Harness from "../blocks/test/Harness.svelte";

const tpl = (over: object = {}) => ({
	name: "default",
	title: "Invoice email",
	subject: "Invoice {{invoice.number}}",
	body: "Hello,\n\nPlease find attached invoice {{invoice.number}}.",
	built_in: true,
	in_vault: false,
	problem: null,
	used_by: [],
	...over,
});

const show = () => render(Harness, { props: { screen: EmailTemplates } });
const tick = () => new Promise((r) => setTimeout(r, 300));

beforeEach(() => {
	api.commands.emailTemplates.mockResolvedValue([
		tpl(),
		tpl({ name: "reminder-1", title: "First reminder", subject: "Reminder" }),
		tpl({ name: "weekly", title: null, built_in: false, in_vault: true, used_by: ["Example Ltd"] }),
	]);
	api.commands.emailTemplatePreview.mockImplementation(async (d: { subject: string }) => ({
		subject: d.subject.replace("{{invoice.number}}", "AS-38/2026"),
		html: "<p>Hello</p>",
		warnings: d.subject.includes("{{totl}}") ? ["{{totl}} isn't a placeholder"] : [],
		invoice: "AS-38/2026",
	}));
});
afterEach(() => {
	cleanup();
	vi.clearAllMocks();
});

describe("Email templates", () => {
	// scenario: MAIL-11
	it("lists the app's templates and mine, and saves a change from the top bar", async () => {
		show();
		await screen.findByRole("button", { name: "Open Invoice email" });
		expect(screen.getByText(/The app's\. Invoice/)).toBeTruthy();
		expect(screen.getByText(/Yours\. Invoice/)).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Open Invoice email" }));
		const subject = screen.getByLabelText("Subject") as HTMLInputElement;
		expect(subject.value).toBe("Invoice {{invoice.number}}");
		expect(screen.getByRole("button", { name: "Add a placeholder to Subject" })).toBeTruthy();
		expect(screen.getByRole("button", { name: "Add a placeholder to Message" })).toBeTruthy();
		const save = screen.getByRole("button", { name: "Save" }) as HTMLButtonElement;
		expect(save.disabled).toBe(true);
		await fireEvent.input(subject, { target: { value: "Bill {{invoice.number}}" } });
		expect(screen.getByRole("status", { name: "Unsaved changes" })).toBeTruthy();
		api.commands.emailTemplates.mockResolvedValue([
			tpl({ subject: "Bill {{invoice.number}}", in_vault: true }),
		]);
		await fireEvent.click(save);
		await waitFor(() =>
			expect(api.commands.saveEmailTemplate).toHaveBeenCalledWith(
				"default",
				"Bill {{invoice.number}}",
				"Hello,\n\nPlease find attached invoice {{invoice.number}}.",
			),
		);
		await screen.findByText("Saved. The next emails use it.");

		// Changed in the vault: it can go back to the app's.
		await fireEvent.click(screen.getByRole("button", { name: "Use the app's" }));
		await fireEvent.click(screen.getAllByRole("button", { name: "Use the app's" }).at(-1)!);
		await waitFor(() => expect(api.commands.removeEmailTemplate).toHaveBeenCalledWith("default"));
	});

	// scenario: MAIL-12
	it("previews the email as I type, with its warnings", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Open Invoice email" }));
		await tick();
		expect(screen.getByText("Filled in from AS-38/2026.")).toBeTruthy();
		expect(screen.getByText("Invoice AS-38/2026")).toBeTruthy();
		expect((screen.getByTitle("Email") as HTMLIFrameElement).getAttribute("srcdoc")).toBe(
			"<p>Hello</p>",
		);
		await fireEvent.input(screen.getByLabelText("Subject"), { target: { value: "{{totl}}" } });
		await tick();
		expect(screen.getByRole("list", { name: "Template warnings" }).textContent).toContain(
			"{{totl}} isn't a placeholder",
		);
		expect(api.commands.emailTemplatePreview).toHaveBeenLastCalledWith(
			{ subject: "{{totl}}", body: "Hello,\n\nPlease find attached invoice {{invoice.number}}." },
			null,
		);
	});

	// scenario: MAIL-13
	it("adds my own template by name, and says why it can't be deleted while in use", async () => {
		api.commands.createEmailTemplate.mockResolvedValue("weekly");
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "New template" }));
		await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Weekly" } });
		await fireEvent.click(screen.getByRole("button", { name: "Add template" }));
		await waitFor(() => expect(api.commands.createEmailTemplate).toHaveBeenCalledWith("Weekly"));
		await screen.findByText(/templates\/email\/weekly\.md\. Used by Example Ltd\./);
		api.commands.removeEmailTemplate.mockRejectedValueOnce({
			kind: "email",
			message: "Example Ltd uses this template. Pick another one there first.",
		});
		await fireEvent.click(screen.getByRole("button", { name: "Delete template" }));
		await fireEvent.click(screen.getByRole("button", { name: "Delete" }));
		expect(await screen.findByText(/Example Ltd uses this template/)).toBeTruthy();
	});

	it("asks before leaving a changed template", async () => {
		show();
		await fireEvent.click(await screen.findByRole("button", { name: "Open Invoice email" }));
		await fireEvent.input(screen.getByLabelText("Subject"), { target: { value: "x" } });
		await fireEvent.click(screen.getByRole("button", { name: "Back to email templates" }));
		expect(screen.getByRole("dialog", { name: "Save changes to this template?" })).toBeTruthy();
		await fireEvent.click(screen.getByRole("button", { name: "Don't save" }));
		expect(await screen.findByRole("button", { name: "Open Invoice email" })).toBeTruthy();
		expect(api.commands.saveEmailTemplate).not.toHaveBeenCalled();
	});
});
