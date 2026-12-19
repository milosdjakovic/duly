// What a screen can put into the app shell: actions in the top bar, and a guard asked before
// leaving the section (unsaved changes). AppShell provides it; screens use `useShell()`.
import { getContext, setContext, untrack, type Snippet } from "svelte";
import { History, type Place } from "./history.svelte";

/** The top bar's main button: the shell keeps one, so a new label morphs instead of a new button. */
export type Primary = {
	label: string;
	onclick: () => void;
	disabled?: boolean;
	/** A tooltip, e.g. "Save (⌘S)". */
	title?: string;
	variant?: "primary" | "secondary";
};

export class ShellSlot {
	/** Anything before the main button (the unsaved dot, secondary buttons); fades as it changes. */
	actions = $state<Snippet | null>(null);
	/** The main button at the bar's right end, or none. */
	primary = $state.raw<Primary | null>(null);
	/** What the current screen is for: the shell shows it behind a ? in the pane's bottom-right corner. */
	help = $state.raw<{ about: string; text: string } | null>(null);
	/** Where the user has been: the top bar's back and forward buttons. */
	history = new History();
	/** True while back or forward reopens a place: what screens report meanwhile isn't a visit. */
	moving = false;
	/** Per section, how to reopen one of its places (a record, or the list for null). */
	reopen: Record<string, ((record: string | null) => void) | undefined> = {};

	/** A screen says where it is: its list (record null) or an open record, named by `label`. */
	here(section: string, record: string | null, label: string) {
		if (!this.moving) untrack(() => this.history.visit({ section, record, label }));
	}
	/** The shell says which section (and Settings tab) is showing. */
	enter(place: Place) {
		if (!this.moving) untrack(() => this.history.enter(place));
	}
	/** A screen with records says how back and forward reopen them; returns the undo for onMount. */
	reopens(section: string, open: (record: string | null) => void) {
		this.reopen[section] = open;
		return () => {
			if (this.reopen[section] === open) this.reopen[section] = undefined;
		};
	}

	/** Asked before switching sections; resolve `false` to stay. */
	guard: ((to?: Place) => Promise<boolean>) | null = null;
	/** Switches section (asking the guard first), e.g. from a company to Settings → Tax. */
	go: (
		section:
			| "overview"
			| "invoices"
			| "quotes"
			| "schedules"
			| "clients"
			| "services"
			| "companies"
			| "reports"
			| "settings",
	) => Promise<boolean> = async () => false;
	/** The Settings tab shown when Settings opens next, e.g. "tax" from a company. */
	settingsTab = $state<SettingsTab>("vault");
	/** A part of that tab to show, once, e.g. "templates" on Email. */
	settingsAnchor = $state<string | null>(null);

	/** An invoice another section made (e.g. "New invoice" on a client), opened by Invoices. */
	invoiceToOpen = $state<string | null>(null);

	/** Filters Invoices opens with once, e.g. a client's unpaid invoices from Reports. */
	invoiceFilters = $state.raw<InvoicesFor | null>(null);

	/** Shows Invoices filtered, e.g. to one client's unpaid invoices (asking the guard first; if
	 * the guard keeps the user where they are, the filters aren't kept for later). */
	async showInvoices(filters: InvoicesFor) {
		this.invoiceFilters = filters;
		if (!(await this.go("invoices"))) this.invoiceFilters = null;
	}

	/** Shows the invoice at `path` in Invoices, e.g. a draft just made for a client. */
	openInvoice(path: string) {
		this.invoiceToOpen = path;
		this.go("invoices");
	}

	/** Opens a Settings tab, e.g. "tax" from a form's "Manage tax codes" (asking the guard first). */
	manage(tab: SettingsTab) {
		this.settingsTab = tab;
		this.go("settings");
	}
}

/** What Invoices opens filtered to, from another screen. */
export type InvoicesFor = { client: string | null; company: string | null; status: "outstanding" };

const KEY = Symbol("shell");

export function provideShell(): ShellSlot {
	return setContext(KEY, new ShellSlot());
}

/** The shell's slot, or `undefined` outside the shell (e.g. a component test). */
export function useShell(): ShellSlot | undefined {
	return getContext<ShellSlot | undefined>(KEY);
}

/** The Settings tabs in order, with their names. */
export const SETTINGS_TABS: { id: SettingsTab; label: string }[] = [
	{ id: "vault", label: "Vault" },
	{ id: "languages", label: "Languages" },
	{ id: "email", label: "Email" },
	{ id: "tax", label: "Tax" },
	{ id: "groups", label: "Country groups" },
	{ id: "blocks", label: "Invoice blocks" },
	{ id: "export", label: "Export" },
	{ id: "agents", label: "Agents" },
	{ id: "appearance", label: "Appearance" },
	{ id: "computer", label: "This computer" },
];

export type SettingsTab =
	| "vault"
	| "languages"
	| "email"
	| "tax"
	| "groups"
	| "blocks"
	| "export"
	| "agents"
	| "appearance"
	| "computer";
