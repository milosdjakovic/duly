<!--
  Payments: what a sent invoice was paid and what is still owed (F012), with Mark as paid and a
  way to take back a payment recorded by mistake. The amounts and the status come from Rust.
  `receivedIn`: the currency money arrives in, when not the invoice's own (its company's VAT limit
  currency, F043): a payment then asks what arrived, and each payment can have it added later.
  A payment recorded from a bank statement (#8) names it as its proof: its button shows the file.
  <Payments payments={inv.payments} owed={file.owed} {currency} receivedIn={file.received_in} {busy} {error} onpay={pay} onremove={remove} onreceived={setReceived} onproof={reveal} />
-->
<script lang="ts">
	import type { Invoice, NewPayment } from "$lib/api";
	import { formatMoney, moneyInput, parseMoney } from "$lib/money";
	import { X } from "@lucide/svelte";
	import { Button, Dialog, Input } from "$lib/ui";
	import { formatDate, localToday } from "./format";

	let {
		payments,
		owed,
		currency,
		receivedIn = null,
		busy = false,
		error = "",
		onpay,
		onremove,
		onreceived,
		onproof,
	}: {
		payments: NonNullable<Invoice["payments"]>;
		owed: number;
		currency: string | null;
		receivedIn?: string | null;
		busy?: boolean;
		error?: string;
		/** Resolves true when it was recorded, so the dialog closes. */
		onpay: (p: NewPayment) => Promise<boolean>;
		onremove: (index: number) => void;
		/** What arrived for payment `index` (null clears it). Resolves true when saved. */
		onreceived?: (index: number, amount: number | null) => Promise<boolean>;
		/** Shows a payment's proof, a vault path, in the file manager. */
		onproof?: (path: string) => void;
	} = $props();

	const fileName = (path: string) => path.split("/").pop() ?? path;

	let open = $state(false);
	let date = $state("");
	let amount = $state("");
	let note = $state("");
	let arrived = $state("");
	let typo = $state("");
	/** The payment whose arrived amount is being added later. */
	let arriving = $state<number | null>(null);
	let arrivedLater = $state("");
	let laterTypo = $state("");
	let removing = $state<number | null>(null);

	export function ask() {
		date = localToday();
		amount = moneyInput(owed, currency);
		note = "";
		arrived = "";
		typo = "";
		open = true;
	}

	async function save() {
		const minor = parseMoney(amount, currency);
		if (minor == null) {
			typo = "Write the amount, like 300.00.";
			return;
		}
		const got = receivedIn && arrived.trim() ? parseMoney(arrived, receivedIn) : null;
		if (receivedIn && arrived.trim() && got == null) {
			typo = `Write what arrived in ${receivedIn}, like 117000.00.`;
			return;
		}
		typo = "";
		const p: NewPayment = { date, amount: minor, method: null, note: note || null };
		if (got != null && receivedIn)
			Object.assign(p, { received: got, received_currency: receivedIn });
		const ok = await onpay(p);
		if (ok) open = false;
	}

	function askArrived(i: number) {
		const p = payments[i];
		arrivedLater = p.received != null ? moneyInput(p.received, receivedIn) : "";
		laterTypo = "";
		arriving = i;
	}

	async function saveArrived() {
		if (arriving === null || !onreceived) return;
		const got = arrivedLater.trim() ? parseMoney(arrivedLater, receivedIn) : null;
		if (arrivedLater.trim() && got == null) {
			laterTypo = `Write what arrived in ${receivedIn}, like 117000.00.`;
			return;
		}
		if (await onreceived(arriving, got ?? null)) arriving = null;
	}
</script>

<section aria-labelledby="inv-payments" class="flex flex-col gap-3">
	<div class="flex flex-wrap items-center gap-3">
		<h3 id="inv-payments" class="flex-1 text-base font-semibold">Payments</h3>
		{#if owed > 0}
			<Button onclick={ask} disabled={busy}>Mark as paid</Button>
		{/if}
	</div>
	<p class="text-sm" aria-label="Outstanding">
		{owed > 0 ? `${formatMoney(owed, currency)} outstanding` : "Paid in full"}
	</p>
	{#if payments.length}
		<ul class="flex flex-col divide-y divide-border rounded-md border border-border text-sm">
			{#each payments as p, i (i)}
				<li class="flex flex-wrap items-center gap-3 px-3 py-2">
					<span class="text-muted-foreground">{formatDate(p.date ?? "")}</span>
					<span class="flex-1 tabular-nums">{formatMoney(p.amount ?? 0, currency)}</span>
					{#if p.note}<span class="min-w-0 break-words text-muted-foreground">{p.note}</span>{/if}
					{#if p.proof && onproof}
						<Button
							variant="tertiary"
							aria-label="Show {fileName(p.proof)}, the proof of the payment of {formatDate(p.date ?? '')}"
							onclick={() => onproof(p.proof ?? "")}
						>
							{fileName(p.proof)}
						</Button>
					{/if}
					{#if p.received != null && !(receivedIn && onreceived)}
						<span class="text-muted-foreground">
							{formatMoney(p.received, p.received_currency ?? "")} arrived
						</span>
					{/if}
					{#if receivedIn && onreceived}
						{#if p.received != null}
							<Button
								variant="tertiary"
								aria-label="Change what arrived for the payment of {formatDate(p.date ?? '')}"
								disabled={busy}
								onclick={() => askArrived(i)}
							>
								{formatMoney(p.received, p.received_currency ?? receivedIn)} arrived
							</Button>
						{:else}
							<Button
								variant="secondary"
								aria-label="What arrived in {receivedIn} for the payment of {formatDate(
									p.date ?? '',
								)}"
								disabled={busy}
								onclick={() => askArrived(i)}
							>
								Add what arrived
							</Button>
						{/if}
					{/if}
					<Button
						icon
						variant="tertiary"
						aria-label="Remove the payment of {formatDate(p.date ?? '')}"
						disabled={busy}
						onclick={() => (removing = i)}
					>
						<X />
					</Button>
				</li>
			{/each}
		</ul>
	{/if}
	{#if error && !open}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
</section>

<Dialog
	bind:open
	title="Mark as paid"
	description="What came in, and when. Part payments are fine."
>
	<div class="grid gap-4 sm:grid-cols-2">
		<Input label="Paid on" type="date" bind:value={date} />
		<Input
			label="Amount"
			inputmode="decimal"
			bind:value={amount}
			description={currency ?? undefined}
		/>
		{#if receivedIn}
			<Input
				label="Arrived in {receivedIn}"
				inputmode="decimal"
				bind:value={arrived}
				description="What the bank credited, for the VAT limit. Optional: it can be added later."
			/>
		{/if}
		<Input
			class="sm:col-span-2"
			label="Note"
			bind:value={note}
			placeholder="Optional, like the bank reference"
		/>
	</div>
	{#if typo || error}
		<p role="alert" class="text-sm text-destructive">{typo || error}</p>
	{/if}
	{#snippet footer()}
		<Button onclick={save} disabled={busy || !date}>Record payment</Button>
	{/snippet}
</Dialog>

<Dialog
	open={arriving !== null}
	title="What arrived"
	description="What the bank credited for this payment, in {receivedIn}. It counts toward the VAT limit."
	onclose={() => (arriving = null)}
>
	<Input label="Arrived in {receivedIn}" inputmode="decimal" bind:value={arrivedLater} />
	{#if laterTypo || error}
		<p role="alert" class="text-sm text-destructive">{laterTypo || error}</p>
	{/if}
	{#snippet footer()}
		<Button onclick={saveArrived} disabled={busy}>Save</Button>
	{/snippet}
</Dialog>

<Dialog
	open={removing !== null}
	title="Remove this payment?"
	description="The invoice shows the outstanding amount again. Its history keeps what was removed."
	onclose={() => (removing = null)}
>
	{#snippet footer()}
		<Button
			variant="danger"
			onclick={() => {
				if (removing !== null) onremove(removing);
				removing = null;
			}}
		>
			Remove
		</Button>
	{/snippet}
</Dialog>
