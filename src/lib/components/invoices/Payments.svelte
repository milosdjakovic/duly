<!--
  Payments: what a sent invoice was paid and what is still owed (F012), with Mark as paid and a
  way to take back a payment recorded by mistake. The amounts and the status come from Rust.
  <Payments payments={inv.payments} owed={file.owed} {currency} {busy} {error} onpay={pay} onremove={remove} />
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
		busy = false,
		error = "",
		onpay,
		onremove,
	}: {
		payments: NonNullable<Invoice["payments"]>;
		owed: number;
		currency: string | null;
		busy?: boolean;
		error?: string;
		/** Resolves true when it was recorded, so the dialog closes. */
		onpay: (p: NewPayment) => Promise<boolean>;
		onremove: (index: number) => void;
	} = $props();

	let open = $state(false);
	let date = $state("");
	let amount = $state("");
	let note = $state("");
	let typo = $state("");
	let removing = $state<number | null>(null);

	export function ask() {
		date = localToday();
		amount = moneyInput(owed, currency);
		note = "";
		typo = "";
		open = true;
	}

	async function save() {
		const minor = parseMoney(amount, currency);
		if (minor == null) {
			typo = "Write the amount, like 300.00.";
			return;
		}
		typo = "";
		const ok = await onpay({ date, amount: minor, method: null, note: note || null });
		if (ok) open = false;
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
