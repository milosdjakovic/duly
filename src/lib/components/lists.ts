// What each section showed last, so switching back to it draws that at once (and refreshes it
// underneath) instead of a blank pane or a spinner and then a jump (NAV-19). The lists are also
// fetched ahead once a vault opens (warmLists), so even a first visit draws at once. Forgotten
// when another vault opens, so one vault's records never show in another.
import {
	commands,
	type ClientCard,
	type CompanyCard,
	type Dashboard,
	type Income,
	type InvoiceCard,
	type QuoteCard,
	type NamedPeriod,
	type ScheduleCard,
	type ServiceCard,
	type TaxReport,
	type Unpaid,
} from "$lib/api";

type Option = { value: string; label: string };
type Got<T> = { key: string; data: T } | null;

type Lists = {
	clients: ClientCard[] | null;
	companies: CompanyCard[] | null;
	services: ServiceCard[] | null;
	invoices: InvoiceCard[] | null;
	quotes: QuoteCard[] | null;
	schedules: ScheduleCard[] | null;
	dashboard: Dashboard | null;
	/** Reports: its choices and each tab's last result, with the filter it was for. */
	reports: {
		periods: NamedPeriod[];
		clients: Option[];
		companies: Option[];
		income: Got<Income>;
		unpaid: Got<Unpaid>;
		tax: Got<TaxReport>;
	} | null;
};

export const lastList: Lists = {
	clients: null,
	companies: null,
	services: null,
	invoices: null,
	quotes: null,
	schedules: null,
	dashboard: null,
	reports: null,
};

let vault: string | null = null;

/** Drops everything remembered. */
export function forgetLists() {
	for (const k of Object.keys(lastList) as (keyof Lists)[]) lastList[k] = null;
}

/** Call with the open vault's path whenever it may have changed. */
export function listsFor(path: string | null | undefined) {
	if ((path ?? null) === vault) return;
	vault = path ?? null;
	forgetLists();
}

/** Fetches the lists no section has fetched yet, for the open vault; quietly, as they're only a
 * head start (each section asks again when it opens). */
export async function warmLists() {
	const from = vault;
	const fill = async <K extends "invoices" | "clients" | "services" | "schedules">(
		k: K,
		get: () => Promise<Lists[K]>,
	) => {
		if (lastList[k]) return;
		try {
			const got = await get();
			if (vault === from && !lastList[k]) lastList[k] = got;
		} catch {
			// The section says what's wrong when it opens.
		}
	};
	await Promise.all([
		fill("invoices", () => commands.listInvoices()),
		fill("clients", () => commands.listClients()),
		fill("services", async () => (await commands.listServices()).cards),
		fill("schedules", () => commands.listSchedules()),
	]);
}
