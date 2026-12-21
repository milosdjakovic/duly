<!--
  BankImportDialog: payments from a bank statement (#8). Picks the CSV the bank exports and shows
  each payment in with the invoices it pays, found by Rust (by their numbers, else the amount). Any
  row can be set to another invoice or none, made to pay more invoices (#18), and the columns
  changed when they weren't found; Rust reads the file again each time. Record records them all, keeping the statement as proof.
  <BankImportDialog bind:open onrecorded={(text) => (notice = text)} />
-->
<script lang="ts">
	import {
		commands,
		errorText,
		pickCsv,
		type BankColumns,
		type BankRow,
		type BankStatement,
	} from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Button, Dialog, Disclosure, Input, Select } from "$lib/ui";
	import { formatDate } from "./format";

	let {
		open = $bindable(false),
		onrecorded,
	}: { open?: boolean; onrecorded: (text: string) => void } = $props();

	let file = $state<string | null>(null);
	let statement = $state<BankStatement | null>(null);
	let columns = $state<BankColumns | null>(null);
	let choices = $state<Record<number, string[]>>({});
	let busy = $state(false);
	let error = $state("");
	let asked = 0;

	const NONE = "none";
	const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
	const ready = (r: BankRow) => !r.already && !r.problem;
	/** The payments recording makes: one on each invoice a row pays something on. */
	const toRecord = $derived(
		(statement?.rows ?? []).filter(ready).flatMap((r) => r.parts.filter((p) => (p.pays ?? 0) > 0)),
	);
	const paths = (r: BankRow) => r.parts.map((p) => p.invoice);

	const columnItems = $derived([
		{ value: NONE, label: "None" },
		...(statement?.headers ?? []).map((h, i) => ({ value: String(i), label: h || `Column ${i + 1}` })),
	]);
	const orderItems = [
		{ value: "dmy", label: "Day first, 31.12.2026" },
		{ value: "mdy", label: "Month first, 12/31/2026" },
	];

	const openItems = () =>
		(statement?.open ?? []).map((o) => ({
			value: o.path,
			label: `${o.number} · ${o.client} · ${formatMoney(o.owed ?? 0, o.currency)} owed`,
		}));

	/** The invoices the first select offers: any open one, or none. */
	function invoiceItems(row: BankRow) {
		const items = [{ value: NONE, label: "No invoice" }, ...openItems()];
		const first = row.parts[0];
		if (first && !items.some((i) => i.value === first.invoice)) {
			items.push({ value: first.invoice, label: first.number });
		}
		return items;
	}
	/** The open invoices a row can also pay: those it doesn't pay yet. */
	const moreItems = (row: BankRow) => openItems().filter((i) => !paths(row).includes(i.value));

	function how(row: BankRow): string {
		if (row.already) return `Already recorded on ${row.already}`;
		if (row.parts.length === 0) return "Not recorded";
		const several = row.parts.length > 1;
		const amounts = row.parts.map((p) => formatMoney(p.pays ?? 0, row.pays_currency));
		const pays = several
			? `Pays ${row.parts.map((p, i) => `${p.pays ? amounts[i] : "nothing"} on ${p.number}`).join(" and ")}`
			: row.received != null
				? `Pays ${amounts[0]} in full`
				: `Pays ${amounts[0]}`;
		const by =
			row.how === "number"
				? several
					? "found by their numbers"
					: "found by its number"
				: row.how === "amount"
					? several
						? "found by their amount"
						: "found by its amount"
					: "chosen";
		return `${pays}, ${by}`;
	}

	/** Reads the file again with the columns and choices as they are now. */
	async function load() {
		if (!file) return;
		const mine = ++asked;
		busy = true;
		try {
			const s = await commands.readBankStatement(file, columns, choices);
			if (mine !== asked) return;
			statement = s;
			columns = s.columns;
			error = "";
		} catch (e) {
			if (mine === asked) error = errorText(e);
		} finally {
			if (mine === asked) busy = false;
		}
	}

	async function choose() {
		const picked = await pickCsv("A bank statement, saved as CSV");
		if (!picked) return;
		file = picked;
		columns = null;
		choices = {};
		statement = null;
		await load();
	}

	function setColumn(key: "date" | "credit" | "payer" | "currency", value: string) {
		if (!columns) return;
		const i = value === NONE ? null : Number(value);
		columns = key === "credit" ? { ...columns, credit: i, amount: null } : { ...columns, [key]: i };
		load();
	}
	function setText(value: string) {
		if (!columns) return;
		columns = { ...columns, text: value === NONE ? [] : [Number(value)] };
		load();
	}
	function setColumns(change: Partial<BankColumns>) {
		if (!columns) return;
		columns = { ...columns, ...change };
		load();
	}
	function setPaths(row: BankRow, list: string[]) {
		choices = { ...choices, [row.line]: list };
		load();
	}
	/** The first select: one invoice, or none. */
	const pick = (row: BankRow, value: string) => setPaths(row, value === NONE ? [] : [value]);
	const also = (row: BankRow, value: string) => setPaths(row, [...paths(row), value]);
	const remove = (row: BankRow, path: string) =>
		setPaths(
			row,
			paths(row).filter((p) => p !== path),
		);

	async function record() {
		if (!file || busy) return;
		busy = true;
		error = "";
		try {
			const done = await commands.recordBankStatement(file, columns, choices);
			const failed = done.failed.map((f) => `Line ${f.line}: ${f.message}`).join(" ");
			const text =
				`Recorded ${plural(done.recorded, "payment", "payments")}.` +
				(done.proof ? ` The statement is kept in ${done.proof}.` : "") +
				(failed ? ` Not recorded: ${failed}` : "");
			reset();
			open = false;
			onrecorded(text);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	function reset() {
		file = null;
		statement = null;
		columns = null;
		choices = {};
		error = "";
	}
	const value = (i: number | null | undefined) => (i == null ? NONE : String(i));
</script>

<Dialog
	bind:open
	onclose={reset}
	class="sm:max-w-5xl"
	title="Payments from a bank statement"
	description="Choose the CSV your bank exports. Each payment in is matched to the invoices it pays, by their numbers, else its amount; one payment can pay several. Check them, then record them all; the statement is kept in the vault as their proof."
>
	{#if statement && columns}
		<Disclosure summary="Columns" open={statement.problem !== null}>
			<div class="grid gap-4 pt-2 sm:grid-cols-3">
				<Select
					label="Date"
					items={columnItems}
					value={value(columns.date)}
					onchange={(v) => setColumn("date", v)}
				/>
				<Select
					label="Money in"
					items={columnItems}
					value={value(columns.credit ?? columns.amount)}
					onchange={(v) => setColumn("credit", v)}
					description="Money out, below zero or empty here, is left out."
				/>
				<Select
					label="What the payer wrote"
					items={columnItems}
					value={value(columns.text[0])}
					onchange={setText}
					description="Searched for invoice numbers."
				/>
				<Select
					label="Payer"
					items={columnItems}
					value={value(columns.payer)}
					onchange={(v) => setColumn("payer", v)}
				/>
				<Select
					label="Currency"
					items={columnItems}
					value={value(columns.currency)}
					onchange={(v) => setColumn("currency", v)}
				/>
				{#if columns.currency == null}
					<Input
						label="Account currency"
						value={columns.account_currency}
						onchange={(e) =>
							setColumns({ account_currency: (e.currentTarget as HTMLInputElement).value })}
						description="The file has no currency column."
					/>
				{/if}
				<Select
					label="Dates"
					items={orderItems}
					value={columns.date_order}
					onchange={(v) => setColumns({ date_order: v })}
				/>
			</div>
		</Disclosure>

		{#if statement.problem}
			<p role="alert" class="text-sm text-destructive">{statement.problem}</p>
		{:else}
			<p class="text-sm" role="status" aria-label="Statement summary">
				{plural(statement.rows.length, "payment in", "payments in")}, {plural(
					toRecord.length,
					"to record",
					"to record",
				)}.
			</p>
			<ul
				aria-label="Payments in"
				class="flex flex-col divide-y divide-border rounded-md border border-border text-sm"
			>
				{#each statement.rows as r (r.line)}
					<li class="grid gap-3 px-3 py-3 sm:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
						<div class="flex min-w-0 flex-col gap-1">
							<span class="flex flex-wrap gap-x-3">
								<span class="text-muted-foreground">{formatDate(r.date)}</span>
								<span class="font-medium tabular-nums">{formatMoney(r.amount ?? 0, r.currency)}</span>
								{#if r.payer}<span class="min-w-0 break-words">{r.payer}</span>{/if}
							</span>
							{#if r.text}<span class="min-w-0 break-words text-muted-foreground">{r.text}</span>{/if}
						</div>
						<div class="flex min-w-0 flex-col gap-1">
							<Select
								label="Line {r.line} pays"
								items={invoiceItems(r)}
								value={r.parts[0]?.invoice ?? NONE}
								onchange={(v) => pick(r, v)}
								disabled={busy}
							/>
							{#each r.parts.slice(1) as p (p.invoice)}
								<span class="flex items-center justify-between gap-3">
									<span>and {p.number}</span>
									<Button
										variant="tertiary"
										onclick={() => remove(r, p.invoice)}
										disabled={busy}
										aria-label="Remove {p.number} from line {r.line}"
									>
										Remove
									</Button>
								</span>
							{/each}
							{#if r.parts.length > 0 && !r.already && moreItems(r).length > 0}
								{#key paths(r).join()}
									<Select
										label="Line {r.line} also pays"
										placeholder="Another invoice"
										items={moreItems(r)}
										value=""
										onchange={(v) => also(r, v)}
										disabled={busy}
									/>
								{/key}
							{/if}
							<span class="text-muted-foreground">{how(r)}</span>
							{#if r.received != null}
								<span class="text-muted-foreground">
									{formatMoney(r.received, r.received_currency)} arrived
								</span>
							{/if}
							{#if r.note}<span class="text-muted-foreground">{r.note}</span>{/if}
							{#if r.problem}<span class="text-destructive">{r.problem}</span>{/if}
						</div>
					</li>
				{:else}
					<li class="px-3 py-3 text-muted-foreground">No money in.</li>
				{/each}
			</ul>
		{/if}
	{/if}
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" onclick={choose} disabled={busy}>
			{statement ? "Choose another file" : "Choose a CSV file"}
		</Button>
		{#if statement && !statement.problem}
			<Button onclick={record} disabled={busy || toRecord.length === 0}>
				Record {plural(toRecord.length, "payment", "payments")}
			</Button>
		{/if}
	{/snippet}
</Dialog>
