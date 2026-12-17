<!--
  SendManyDialog: several drafts sent at once, one email with all of them (same client) or one
  email each from its template. Numbers follow the drafts' periods. After sending, each row says
  how it went. The sending happens in Rust; this only shows and collects.
  <SendManyDialog bind:open drafts={cards} preselect onsent={refresh} />
-->
<script lang="ts">
	import { untrack } from "svelte";
	import { commands, errorText, type InvoiceCard } from "$lib/api";
	import { formatMoney } from "$lib/money";
	import { Button, Checkbox, Dialog, Input, Select, TagInput, Textarea } from "$lib/ui";
	import { rangeText } from "./format";

	type Row = { path: string; number: string | null; problem: string | null; note?: string | null };

	let {
		open = $bindable(false),
		drafts,
		preselect = false,
		onsent,
	}: {
		open?: boolean;
		/** The drafts to choose from. */
		drafts: InvoiceCard[];
		/** Start with all of them ticked (drafts just made); otherwise none. */
		preselect?: boolean;
		onsent: () => void;
	} = $props();

	let ticked = $state<Record<string, boolean>>({});
	let mode = $state<"together" | "each">("together");
	let to = $state<string[]>([]);
	let cc = $state<string[]>([]);
	let bcc = $state<string[]>([]);
	// Typed but not added yet: still sent.
	let pending = $state({ to: "", cc: "", bcc: "" });
	let edited = $state(false);
	let composeError = $state("");
	let asked = 0;
	let subject = $state("");
	let body = $state("");
	let account = $state<string | null>(null);
	let composedFor = $state("");
	let busy = $state(false);
	let error = $state("");
	let rows = $state<Row[] | null>(null);

	const chosen = $derived(drafts.filter((d) => ticked[d.path]));
	// One client and one company: what one email can carry.
	const who = (d: InvoiceCard) => `${d.client ?? ""}\n${d.identity ?? ""}`;
	const oneClient = $derived(new Set(chosen.map(who)).size <= 1);
	const together = $derived(mode === "together" && oneClient);
	const modes = $derived([
		{
			value: "together",
			label: oneClient
				? "One email with all of them"
				: "One email with all of them (one client only)",
		},
		{ value: "each", label: "One email each, from its template" },
	]);
	const label = (d: InvoiceCard) =>
		[
			d.client_name,
			d.period_start && d.period_end ? rangeText(d.period_start, d.period_end) : "",
			formatMoney(d.total ?? 0, d.currency),
		]
			.filter(Boolean)
			.join(", ");

	// Only when the dialog opens: the list refreshing after sending mustn't reset it.
	$effect(() => {
		if (open) untrack(reset);
	});
	function reset() {
		ticked = Object.fromEntries(drafts.map((d) => [d.path, preselect]));
		rows = null;
		error = "";
		composeError = "";
		composedFor = "";
		edited = false;
		pending = { to: "", cc: "", bcc: "" };
		mode = new Set(drafts.map(who)).size <= 1 ? "together" : "each";
	}

	// The email for the chosen drafts, filled in again when the choice changes, unless I've
	// changed it already. A late answer for an older choice is dropped.
	$effect(() => {
		const key = chosen.map((d) => d.path).join("\n");
		if (!open || !key || key === composedFor || !oneClient) return;
		composedFor = key;
		const mine = ++asked;
		commands
			.batchEmail(chosen.map((d) => d.path))
			.then((e) => {
				if (mine !== asked) return;
				composeError = e.account ? "" : "There is no email account: add one in Settings, Email.";
				account = e.account ? `${e.account.name} <${e.account.email}>` : null;
				if (edited) return;
				to = e.to;
				cc = e.cc;
				bcc = e.bcc;
				subject = e.subject;
				body = e.body;
			})
			.catch((e) => {
				if (mine === asked) composeError = errorText(e);
			});
	});
	const withPending = (list: string[], typed: string) =>
		typed.trim() ? [...list, typed.trim()] : list;

	async function send() {
		busy = true;
		error = "";
		try {
			const paths = chosen.map((d) => d.path);
			rows = together
				? await commands.sendTogether(paths, {
						to: withPending(to, pending.to),
						cc: withPending(cc, pending.cc),
						bcc: withPending(bcc, pending.bcc),
						subject,
						body,
					})
				: await commands.sendEach(paths);
			onsent();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
	const sentCount = $derived((rows ?? []).filter((r) => !r.problem).length);
</script>

<Dialog
	bind:open
	class="sm:max-w-2xl"
	title={rows ? "Sent" : "Send several invoices"}
	description={rows
		? `${sentCount} of ${rows.length} sent.`
		: "Each gets its number in the order of its period, its PDF is saved, and it's marked sent once the email goes."}
	dismiss={rows ? "Close" : undefined}
>
	{#if rows}
		<ul aria-label="How each went" class="flex flex-col gap-2 text-sm">
			{#each rows as r (r.path)}
				<li>
					<span class="font-medium">{r.number ?? "Not numbered"}</span>
					<span class={r.problem ? "text-destructive" : "text-muted-foreground"}>
						{r.problem ?? (r.note ? `Sent. ${r.note}` : "Sent")}
					</span>
				</li>
			{/each}
		</ul>
	{:else}
		<ul aria-label="Drafts to send" class="flex max-h-56 flex-col gap-2 overflow-auto">
			{#each drafts as d (d.path)}
				<li>
					<Checkbox
						label={label(d)}
						checked={ticked[d.path] ?? false}
						onchange={(c) => (ticked[d.path] = c)}
					/>
				</li>
			{/each}
		</ul>
		<Select label="How" items={modes} bind:value={mode} />
		{#if together}
			{#if account}
				<p class="text-sm text-muted-foreground">From {account}</p>
			{/if}
			<div role="group" aria-label="Email" class="grid gap-4" oninput={() => (edited = true)}>
				<TagInput label="To" type="email" bind:values={to} bind:pending={pending.to} />
				<div class="grid gap-4 sm:grid-cols-2">
					<TagInput label="Cc" type="email" bind:values={cc} bind:pending={pending.cc} />
					<TagInput label="Bcc" type="email" bind:values={bcc} bind:pending={pending.bcc} />
				</div>
				<Input label="Subject" bind:value={subject} />
				<Textarea label="Message" bind:value={body} />
			</div>
		{:else if mode === "together"}
			<p class="text-sm text-muted-foreground">
				The chosen drafts are for different clients, so each gets its own email.
			</p>
		{/if}
	{/if}
	{#if error || (together && composeError && !rows)}
		<p role="alert" class="text-sm text-destructive">{error || composeError}</p>
	{/if}
	{#snippet footer()}
		{#if !rows}
			<Button onclick={send} disabled={busy || chosen.length === 0 || (together && !!composeError)}>
				{together
					? `Send ${chosen.length} in one email`
					: `Send ${chosen.length} ${chosen.length === 1 ? "email" : "emails"}`}
			</Button>
		{/if}
	{/snippet}
</Dialog>
