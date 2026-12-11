// The last list each section showed, so switching back to it draws that list at once (and
// refreshes it underneath) instead of flashing "Opening" and jumping. Forgotten when another
// vault opens, so one vault's records never show in another.
import type { ClientCard, CompanyCard, InvoiceCard, ServiceCard } from "$lib/api";

type Lists = {
	clients: ClientCard[] | null;
	companies: CompanyCard[] | null;
	services: ServiceCard[] | null;
	invoices: InvoiceCard[] | null;
};

export const lastList: Lists = { clients: null, companies: null, services: null, invoices: null };

let vault: string | null = null;

/** Call with the open vault's path whenever it may have changed. */
export function listsFor(path: string | null | undefined) {
	if ((path ?? null) === vault) return;
	vault = path ?? null;
	lastList.clients = lastList.companies = lastList.services = lastList.invoices = null;
}
