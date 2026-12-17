<!--
  QuoteList: every quote, drafts first, then by issue date (latest first). One row each: number
  (or Draft), client, issued, valid until, total, status (Expired once a sent quote's day has
  passed). A draft's main action is Edit; a sent quote's is its PDF.
-->
<script lang="ts">
	import type { QuoteCard } from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Download, Eye, FileText, FolderOpen, Pencil } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import PaneHelp from "../record/PaneHelp.svelte";
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { revealLabel } from "../record/reveal";
	import { formatDate, statusLabel } from "../invoices/format";

	let {
		cards,
		onopen,
		onpdf,
		onexport,
		onadd,
		onreveal,
	}: {
		cards: QuoteCard[];
		onopen: (path: string) => void;
		onpdf: (path: string) => void;
		onexport: (path: string) => void;
		onadd: () => void;
		onreveal: (path: string) => void;
	} = $props();

	const name = (c: QuoteCard) =>
		`${c.number ?? "Draft"}${c.client_name ? ` for ${c.client_name}` : ""}`;
	const draft = (c: QuoteCard) => c.status === "draft";
	const main = (c: QuoteCard) =>
		draft(c)
			? { label: "Edit", icon: Pencil, onclick: () => onopen(c.path) }
			: { label: "PDF", icon: FileText, onclick: () => onpdf(c.path) };
	const more = (c: QuoteCard) => [
		draft(c)
			? { label: "PDF", icon: FileText, onselect: () => onpdf(c.path) }
			: { label: "Details", icon: Eye, onselect: () => onopen(c.path) },
		{ label: "Export PDF", icon: Download, onselect: () => onexport(c.path) },
		{ label: revealLabel, icon: FolderOpen, onselect: () => onreveal(c.path) },
	];
</script>

<PaneHelp
	about="About quotes"
	text="A quote is what you offer a client before the work: the lines of an invoice, valid until a day. Send it, mark it accepted or declined, and make the invoice from it in one step. A quote is never counted as money owed."
/>
{#if cards.length === 0}
	<div class="flex flex-col items-start gap-4">
		<p class="text-sm text-muted-foreground">No quotes yet.</p>
		<Button onclick={onadd}>New quote</Button>
	</div>
{:else}
	<RecordRows label="Quotes" columns="6.5rem minmax(8rem,1fr) 6.5rem 6.5rem 7.5rem 5.5rem">
		{#each cards as card (card.path)}
			<RecordRow name={name(card)} main={main(card)} more={card.problem ? [] : more(card)}>
				<span class="font-medium {card.number ? '' : 'text-muted-foreground'}">
					{card.number ?? "Draft"}
				</span>
				<span class="min-w-0 break-words">
					{card.problem ?? (card.client_name || "No client yet")}
				</span>
				<span class="text-muted-foreground">
					{card.issue_date && !draft(card) ? formatDate(card.issue_date) : ""}
				</span>
				<span class="text-muted-foreground">
					{card.valid_until ? `Until ${formatDate(card.valid_until)}` : ""}
				</span>
				<span class="text-right tabular-nums">{formatMoney(card.total ?? 0, card.currency)}</span>
				<span
					class="justify-self-end rounded-full border px-2 py-0.5 text-xs whitespace-nowrap {card.expired
						? 'border-destructive/50 text-destructive'
						: 'border-border text-muted-foreground'}"
				>
					{card.problem ? "Can't read" : card.expired ? "Expired" : statusLabel(card.status, false)}
				</span>
			</RecordRow>
		{/each}
	</RecordRows>
{/if}
