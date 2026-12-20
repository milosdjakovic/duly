// Typed access to Rust. Screens import from "$lib/api", never from @tauri-apps directly.
import { open } from "@tauri-apps/plugin-dialog";
import { events, type MenuAction } from "./bindings";

export { commands } from "./bindings";
export type {
	AccountView_Serialize as AccountView,
	EmailTemplate_Serialize as EmailTemplate,
	TemplatePreview_Serialize as TemplatePreview,
	Placeholder,
	NewPayment_Deserialize as NewPayment,
	ImportRow_Serialize as ImportRow,
	Dashboard_Serialize as Dashboard,
	Income,
	IncomeRow,
	NamedPeriod,
	ReportFilter_Deserialize as ReportFilter,
	ReportKind,
	TaxReport,
	TaxRow,
	Unpaid_Serialize as Unpaid,
	UnpaidRow_Serialize as UnpaidRow,
	YearTotals,
	VatLimit_Serialize as VatLimit,
	AgentsView,
	Conflict,
	HistoryView,
	ClientOwed,
	Late_Serialize as Late,
	ScheduleCard_Serialize as ScheduleCard,
	ScheduleFile_Serialize as ScheduleFile,
	Schedule_Serialize as Schedule,
	ScheduleLine_Serialize as ScheduleLine,
	PeriodView,
	EmailAccount_Deserialize as EmailAccount,
	Preset,
	ClientCard,
	ClientDeleteResult,
	ClientFile,
	ClientOptions,
	ClientPrice,
	CompanyChoice,
	CompanyCard,
	CompanyFile,
	DeleteResult,
	ImageChange,
	ImageChanges,
	SaveResult,
	ServiceCard,
	ServiceCards,
	ServiceDeleteResult,
	ServiceFile,
	LineDefaults,
	Computed,
	FirstNumber,
	Format as NumberFormat,
	Invoice,
	InvoiceBlock,
	InvoiceCard,
	QuoteCard,
	Made as QuoteMade,
	Language,
	Example as FormatExample,
	Defaults as LanguageDefaults,
	Word as LabelWord,
	WordsState as LanguageWords,
	Change as LanguageChange,
	Columns as BankColumns,
	BankRow,
	Statement as BankStatement,
	OpenInvoice,
	Recorded as BankRecorded,
	InvoiceFile,
	InvoiceSave,
	IssueResult,
	Line,
	Need,
	Party,
	TaxSummary,
	TaxCheck,
	TaxPresets,
	VatSwitch,
	StatementFrom,
	TaxState,
	FolderState,
	Found,
	MenuAction,
	Notice,
	OpenVault,
	Outcome,
	Problem,
	RecentEntry,
	Status,
	VaultError,
} from "./bindings";

/** The system folder picker. `null` if the user cancelled. */
export async function pickFolder(title: string, defaultPath?: string): Promise<string | null> {
	const picked = await open({ directory: true, multiple: false, title, defaultPath });
	return typeof picked === "string" ? picked : null;
}

/** The system file picker for a logo or signature (PNG, JPG, SVG). `null` if cancelled. */
export async function pickImage(title: string): Promise<string | null> {
	const picked = await open({
		multiple: false,
		directory: false,
		title,
		filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "svg"] }],
	});
	return typeof picked === "string" ? picked : null;
}

/** The system file picker for a spreadsheet saved as CSV. `null` if cancelled. */
export async function pickCsv(title: string): Promise<string | null> {
	// The end-to-end run can't drive the native picker: it sets the answer here.
	const answer = (globalThis as { __agentPick?: string }).__agentPick;
	if (answer) return answer;
	const picked = await open({
		multiple: false,
		directory: false,
		title,
		filters: [{ name: "CSV", extensions: ["csv", "txt"] }],
	});
	return typeof picked === "string" ? picked : null;
}

/** The system file picker for a vault backup (zip). `null` if cancelled. */
export async function pickBackup(title: string): Promise<string | null> {
	const answer = (globalThis as { __agentPick?: string }).__agentPick;
	if (answer) return answer;
	const picked = await open({
		multiple: false,
		directory: false,
		title,
		filters: [{ name: "Backup", extensions: ["zip"] }],
	});
	return typeof picked === "string" ? picked : null;
}

/** A readable sentence for an error thrown by a command. */
export function errorText(error: unknown): string {
	if (error && typeof error === "object" && "kind" in error) {
		const e = error as { kind: string; path?: string; message?: string };
		const where = e.path ? ` (${e.path})` : "";
		return e.message
			? `${e.message}${where}`
			: `Something went wrong: ${e.kind.replaceAll("_", " ")}${where}`;
	}
	return String(error);
}

/** Last part of a path, for default names: "/Users/x/My Invoices" → "My Invoices". */
export function folderName(path: string): string {
	return (
		path
			.replace(/[\\/]+$/, "")
			.split(/[\\/]/)
			.pop() || path
	);
}

type Source<T> = { listen(cb: (event: { payload: T }) => void): Promise<() => void> };

/** Listens to a Rust event; returns a function that stops listening (safe to call at once). */
function subscribe<T>(source: Source<T>, fn: (payload: T) => void): () => void {
	let stop: (() => void) | null = null;
	let stopped = false;
	try {
		source
			.listen((e) => fn(e.payload))
			.then((unlisten) => (stopped ? unlisten() : (stop = unlisten)))
			.catch(() => {});
	} catch {
		// No Tauri (tests, browser preview): nothing to listen to.
	}
	return () => {
		stopped = true;
		stop?.();
	};
}

/** Whether a change batch touches `target` (a file, or a folder ending in `/`): the path itself,
 * something inside it, a folder above it (moved or deleted as a whole), or `""`, the whole vault
 * (the OS dropped events, or the folder was away). */
export function touches(paths: string[], target: string): boolean {
	return paths.some(
		(p) => p === "" || p === target || p.startsWith(target) || target.startsWith(`${p}/`),
	);
}

/** Files in the open vault changed (vault-relative paths, in batches). */
export const onVaultChanged = (fn: (paths: string[]) => void) =>
	subscribe(events.vaultChanged, (p) => fn(p.paths));

/** The open vault's folder could, or no longer could, be reached. */
export const onVaultReachable = (fn: (reachable: boolean) => void) =>
	subscribe(events.vaultReachable, (p) => fn(p.reachable));

/** The user picked File ▸ New ▸ something or Import Invoices in the menu bar. */
export const onMenuPicked = (fn: (action: MenuAction) => void) =>
	subscribe(events.menuPicked, (p) => fn(p.action));

/** The user asked to quit or close the window while there are unsaved edits. */
export const onQuitRequested = (fn: () => void) => subscribe(events.quitRequested, () => fn());
