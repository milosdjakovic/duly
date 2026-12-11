<!--
  ImportDialog: past invoices from a spreadsheet saved as CSV. Picks the file, shows what each row
  would become (its number, or why it can't come in), and imports only after I say so. The check
  and the import run in Rust, the check on a copy of the vault.
  <ImportDialog bind:open onimported={refresh} />
-->
<script lang="ts">
	import { commands, errorText, pickCsv, type ImportRow } from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Button, Dialog } from "$lib/ui";
	import { formatDate } from "./format";

	let {
		open = $bindable(false),
		onimported,
	}: { open?: boolean; onimported: (count: number) => void } = $props();

	let file = $state<string | null>(null);
	let rows = $state<ImportRow[] | null>(null);
	let busy = $state(false);
	let error = $state("");

	const ok = $derived((rows ?? []).filter((r) => !r.problem));
	const skipped = $derived((rows ?? []).filter((r) => r.problem));
	const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

	async function choose() {
		error = "";
		const picked = await pickCsv("A spreadsheet of past invoices, saved as CSV");
		if (!picked) return;
		file = picked;
		busy = true;
		try {
			rows = await commands.checkImport(picked);
		} catch (e) {
			rows = null;
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	async function run() {
		if (!file) return;
		busy = true;
		error = "";
		try {
			const done = await commands.runImport(file);
			const count = done.filter((r) => r.given && !r.problem).length;
			reset();
			open = false;
			onimported(count);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	function reset() {
		file = null;
		rows = null;
		error = "";
	}
</script>

<Dialog
	bind:open
	onclose={reset}
	class="sm:max-w-3xl"
	title="Import past invoices"
	description="From a spreadsheet saved as CSV with the columns Client, Invoice, Price, Currency, Issue Date and Paid (Description, Period from and Period to are optional). They come in as sent, paid ones as paid, and your numbers continue after them."
>
	{#if rows}
		<p class="text-sm" role="status" aria-label="Import summary">
			{plural(ok.length, "invoice comes in", "invoices come in")}{skipped.length
				? `, ${plural(skipped.length, "row can't", "rows can't")}`
				: ""}.
		</p>
		<ul
			aria-label="Rows to import"
			class="flex max-h-96 flex-col divide-y divide-border overflow-auto rounded-md border border-border text-sm"
		>
			{#each rows as r (r.line)}
				<li
					class="grid grid-cols-[6.5rem_minmax(6rem,1fr)_6.5rem_7rem_4rem] items-baseline gap-2 px-3 py-2"
				>
					<span class="font-medium">{r.given ?? (r.number || "New")}</span>
					<span class="min-w-0 break-words">{r.client}</span>
					<span class="text-muted-foreground">{formatDate(r.issue_date)}</span>
					<span class="text-right tabular-nums">{formatMoney(r.amount ?? 0, r.currency)}</span>
					<span class="text-right text-muted-foreground">{r.paid ? "Paid" : ""}</span>
					{#if r.problem}
						<span class="col-span-5 text-destructive">Line {r.line}: {r.problem}</span>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" onclick={choose} disabled={busy}>
			{rows ? "Choose another file" : "Choose a CSV file"}
		</Button>
		{#if rows}
			<Button onclick={run} disabled={busy || ok.length === 0}>
				Import {plural(ok.length, "invoice", "invoices")}
			</Button>
		{/if}
	{/snippet}
</Dialog>
