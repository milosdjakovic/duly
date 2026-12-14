<!--
  InvoiceList: every invoice, drafts first, then by issue date (latest first): the register an
  accountant reads. One row each: number (or Draft), client, dates, total, status. Empty: one
  sentence and "New invoice". A draft's main action is Edit; a sent invoice's is its PDF.
-->
<script lang="ts">
	import type { InvoiceCard } from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Banknote, Download, Eye, FileText, FolderOpen, Pencil } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import { NO_FILTERS, passes, type Filters } from "./find";
	import InvoiceFilters from "./InvoiceFilters.svelte";
	import PaneHelp from "../record/PaneHelp.svelte";
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { useShell } from "../shell.svelte";
	import { revealLabel } from "../record/reveal";
	import { formatDate, rangeText, statusLabel } from "./format";

	let {
		cards,
		onopen,
		onpdf,
		onexport,
		onadd,
		onimport,
		onreveal,
		onpay,
		companies = {},
	}: {
		cards: InvoiceCard[];
		onopen: (path: string) => void;
		onpdf: (path: string) => void;
		onexport: (path: string) => void;
		onadd: () => void;
		/** Past invoices from a spreadsheet. */
		onimport: () => void;
		onreveal: (path: string) => void;
		/** Opens a sent invoice to record a payment. */
		onpay: (path: string) => void;
		/** Company names by file name, for the company filter. */
		companies?: Record<string, string>;
	} = $props();

	// Filters another screen opened Invoices with (Reports, a client's unpaid invoices), once.
	const shell = useShell();
	const handed = shell?.invoiceFilters;
	if (shell) shell.invoiceFilters = null;
	let filters = $state<Filters>({ ...NO_FILTERS, ...handed });
	const shown = $derived(cards.filter((c) => passes(c, filters)));
	const name = (c: InvoiceCard) =>
		`${c.number ?? "Draft"}${c.client_name ? ` for ${c.client_name}` : ""}`;
	// A sent invoice can't change: its PDF is what matters (decision 0023). The others are edited.
	const editable = (c: InvoiceCard) => c.status === "draft" || c.status === "issued";
	const main = (c: InvoiceCard) =>
		editable(c)
			? { label: "Edit", icon: Pencil, onclick: () => onopen(c.path) }
			: { label: "PDF", icon: FileText, onclick: () => onpdf(c.path) };
	const more = (c: InvoiceCard) => [
		...((c.owed ?? 0) > 0
			? [{ label: "Mark as paid", icon: Banknote, onselect: () => onpay(c.path) }]
			: []),
		editable(c)
			? { label: "PDF", icon: FileText, onselect: () => onpdf(c.path) }
			: { label: "Details", icon: Eye, onselect: () => onopen(c.path) },
		{ label: "Export PDF", icon: Download, onselect: () => onexport(c.path) },
		{ label: revealLabel, icon: FolderOpen, onselect: () => onreveal(c.path) },
	];
</script>

{#if cards.length > 0}
	<InvoiceFilters {cards} {companies} bind:filters />
{/if}
<PaneHelp
	about="About invoices"
	text="An invoice is what you send a client for your work. Pick a client, add what you did and send it. It gets its number when it's sent and can't change after that. Corrections come as credit notes."
/>
{#if cards.length === 0}
	<div class="flex flex-col items-start gap-4">
		<p class="text-sm text-muted-foreground">No invoices yet.</p>
		<div class="flex flex-wrap gap-3">
			<Button onclick={onadd}>New invoice</Button>
			<Button variant="secondary" onclick={onimport}>Import past invoices</Button>
		</div>
	</div>
{:else}
	{#if shown.length === 0}
		<p class="text-sm text-muted-foreground">No invoices match these filters.</p>
	{/if}
	<RecordRows label="Invoices" columns="6.5rem minmax(8rem,1fr) 6.5rem 7.5rem 5rem">
		{#each shown as card (card.path)}
			<RecordRow name={name(card)} main={main(card)} more={card.problem ? [] : more(card)}>
				<span class="font-medium {card.number ? '' : 'text-muted-foreground'}">
					{card.number ?? "Draft"}
				</span>
				<span class="min-w-0 break-words">
					{card.problem ?? (card.client_name || "No client yet")}
				</span>
				<span class="text-muted-foreground">
					{card.issue_date
						? formatDate(card.issue_date)
						: card.period_start && card.period_end
							? rangeText(card.period_start, card.period_end)
							: ""}
				</span>
				<span class="text-right tabular-nums">
					{card.kind === "credit_note" ? "−" : ""}{formatMoney(card.total ?? 0, card.currency)}
					{#if (card.owed ?? 0) > 0 && card.owed !== card.total}
						<span class="block text-xs text-muted-foreground">
							{formatMoney(card.owed ?? 0, card.currency)} outstanding
						</span>
					{/if}
				</span>
				<span
					class="justify-self-end rounded-full border px-2 py-0.5 text-xs whitespace-nowrap {card.overdue
						? 'border-destructive/50 text-destructive'
						: 'border-border text-muted-foreground'}"
				>
					{card.problem
						? "Can't read"
						: card.kind === "credit_note" && card.status !== "draft"
							? `Credit note${card.status === "cancelled" ? ", cancelled" : ""}`
							: statusLabel(card.status, card.overdue)}
				</span>
			</RecordRow>
		{/each}
	</RecordRows>
{/if}
