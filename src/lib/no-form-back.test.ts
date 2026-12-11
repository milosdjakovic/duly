// Rule: a record's form has no back arrow of its own. The top bar's Back (⌘[) goes back to the
// list, as everywhere else; a second arrow beside the record's name only repeats it. Settings
// editors that aren't in the history yet (invoice blocks, country groups, email accounts, tax
// codes) keep theirs until they are.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const FORMS = [
	"clients/ClientForm.svelte",
	"companies/CompanyForm.svelte",
	"services/ServiceForm.svelte",
	"schedules/ScheduleForm.svelte",
	"invoices/InvoiceEditor.svelte",
];

describe("record forms", () => {
	it("have no back arrow of their own", () => {
		const found = FORMS.filter((f) =>
			/aria-label="Back to /.test(readFileSync(join(__dirname, "components", f), "utf8")),
		);
		expect(found).toEqual([]);
	});
});
