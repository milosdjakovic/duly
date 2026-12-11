<!--
  ScheduleForm: one schedule, the invoice it makes: client, how often, from when, the lines (a
  service fills text and price; anything can be typed over), one invoice per period or combined.
  Saved with the top bar's Save. `slug: null` adds one.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { Plus, X } from "@lucide/svelte";
	import { commands, errorText, type Schedule } from "$lib/api";
	import { Button, Checkbox, Combobox, Dialog, Input, Select, Textarea } from "$lib/ui";
	import { usePlaceholders } from "../placeholders.svelte";
	import { localToday } from "../invoices/format";
	import { badRates, CADENCES, fromDraft, mondayOf, toDraft, type Draft } from "./draft";

	const placeholders = usePlaceholders("text");

	let {
		slug: initialSlug,
		ondeleted,
		ondirty,
		onsaving = () => {},
	}: {
		slug: string | null;
		ondeleted: () => void;
		ondirty: (dirty: boolean) => void;
		onsaving?: (saving: boolean) => void;
	} = $props();

	const EMPTY: Schedule = {
		client: "",
		active: true,
		cadence: "weekly",
		period_display: "workweek",
		starts_on: mondayOf(localToday()),
		lines: [{ description: "" }],
	};
	// svelte-ignore state_referenced_locally
	let slug = $state(initialSlug);
	let base = $state<Schedule>(EMPTY);
	let revision = $state("");
	let draft = $state<Draft>(toDraft(EMPTY));
	let snapshot = $state(JSON.stringify(toDraft(EMPTY)));
	let clients = $state<{ value: string; label: string; currency: string | null }[]>([]);
	let services = $state<{ value: string; label: string }[]>([]);
	let saving = $state(false);
	let error = $state("");
	let tried = $state(false);
	let confirmDelete = $state(false);

	const currency = $derived(clients.find((c) => c.value === draft.client)?.currency ?? null);
	const dirty = $derived(JSON.stringify(draft) !== snapshot);
	const bad = $derived(badRates(draft, currency));
	const periodic = $derived(draft.cadence !== "none");
	const serviceItems = $derived([{ value: "", label: "None, typed below" }, ...services]);
	$effect(() => ondirty(dirty));
	$effect(() => onsaving(saving));

	function show(s: Schedule, rev: string) {
		base = s;
		revision = rev;
		draft = toDraft(s, currency);
		snapshot = JSON.stringify(draft);
	}

	onMount(async () => {
		try {
			const [cl, sv] = await Promise.all([commands.listClients(), commands.listServices()]);
			clients = cl
				.filter((c) => !c.problem)
				.map((c) => ({ value: c.slug, label: c.name, currency: c.currency }));
			services = sv.cards.map((s) => ({ value: s.slug, label: s.name }));
			if (slug) {
				const f = await commands.readSchedule(slug);
				show(f.schedule, f.revision);
			}
		} catch (e) {
			error = errorText(e);
		}
	});

	/** Saves; `true` when it did. */
	export async function save(): Promise<boolean> {
		tried = true;
		error = "";
		if (!draft.client) {
			error = "Choose the client.";
			return false;
		}
		if (periodic && !draft.starts_on) {
			error = "Choose the first day.";
			return false;
		}
		if (bad.length) return false;
		saving = true;
		try {
			const r = await commands.saveSchedule(slug ?? "", fromDraft(draft, base, currency), revision);
			if (r.kind === "changed_on_disk") {
				error =
					"This schedule changed in the vault since it was opened. Go back and open it again.";
				return false;
			}
			slug = r.file.slug;
			show(r.file.schedule, r.file.revision);
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			saving = false;
		}
	}

	async function remove() {
		confirmDelete = false;
		if (!slug) return;
		try {
			await commands.deleteSchedule(slug);
			ondeleted();
		} catch (e) {
			error = errorText(e);
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.metaKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			if (dirty) save();
		}
	}
</script>

<svelte:window {onkeydown} />

<div class="flex max-w-3xl flex-col gap-6">
	<div class="flex items-center gap-2">
		<h2 class="text-xl font-semibold">{slug ? "Schedule" : "New schedule"}</h2>
	</div>

	<section class="grid gap-4 sm:grid-cols-2" aria-label="Schedule">
		<Combobox
			label="Client"
			items={clients}
			bind:value={draft.client}
			error={tried && !draft.client ? "Choose the client." : undefined}
		/>
		<Input
			label="Name"
			bind:value={draft.name}
			placeholder="The client and how often"
			description="Optional, for this list."
		/>
		<Select label="How often" items={CADENCES} bind:value={draft.cadence} />
		{#if periodic}
			<Input
				label="First period starts"
				type="date"
				bind:value={draft.starts_on}
				description="Periods follow from this day, e.g. every Monday."
			/>
		{/if}
	</section>

	{#if periodic}
		<section class="flex flex-col gap-3" aria-label="Periods">
			{#if draft.cadence === "weekly" || draft.cadence === "biweekly"}
				<Checkbox label="Show a week as Monday to Friday" bind:checked={draft.workweek} />
			{/if}
			<Checkbox
				label="Bill a period while it's still under way (at its start)"
				bind:checked={draft.include_current}
			/>
			<Checkbox
				label="Several periods at once make one invoice, a line each"
				bind:checked={draft.combine}
			/>
		</section>
	{/if}

	<section class="flex flex-col gap-3" aria-label="Lines">
		<h3 class="text-sm font-semibold">Lines</h3>
		<p class="text-sm text-muted-foreground">
			A service fills the text and the price; type over either.
			{#if periodic}In the text, {"{{period.start}}"} and {"{{period.end}}"} become each period's days.{/if}
		</p>
		{#each draft.lines as line, i (i)}
			<div
				role="group"
				aria-label="Line {i + 1}"
				class="flex flex-col gap-3 rounded-field border border-border p-3"
			>
				<div class="grid gap-3 sm:grid-cols-2">
					<Select label="Service" items={serviceItems} bind:value={line.service} />
					<Input
						label="Text"
						bind:value={line.description}
						placeholders={placeholders.items}
						placeholder={line.service ? "The service's text" : "What the line says"}
					/>
				</div>
				<div class="flex flex-wrap items-end gap-3">
					<div class="w-28">
						<Input
							label="Quantity"
							bind:value={line.quantity}
							placeholder={line.ask ? "When billing" : "1"}
							inputmode="decimal"
							disabled={line.ask}
						/>
					</div>
					<div class="pb-2">
						<Checkbox label="Ask when billing" bind:checked={line.ask} />
					</div>
					<div class="w-40">
						<Input
							label={currency ? `Price (${currency})` : "Price"}
							bind:value={line.rate}
							placeholder={line.service ? "The service's" : ""}
							inputmode="decimal"
							error={bad.includes(i) ? "Not an amount." : undefined}
						/>
					</div>
					<Button
						class="ml-auto"
						variant="tertiary"
						disabled={draft.lines.length === 1}
						onclick={() => draft.lines.splice(i, 1)}
					>
						<X />Remove line
					</Button>
				</div>
			</div>
		{/each}
		<div>
			<Button
				variant="secondary"
				onclick={() =>
					draft.lines.push({ service: "", description: "", quantity: "", ask: false, rate: "" })}
			>
				<Plus />Add line
			</Button>
		</div>
	</section>

	<Textarea label="Notes" bind:value={draft.notes} description="Printed after the lines." />

	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}

	{#if slug}
		<div>
			<Button variant="secondary" onclick={() => (confirmDelete = true)}>Delete schedule</Button>
		</div>
	{/if}
</div>

<Dialog
	bind:open={confirmDelete}
	title="Delete this schedule?"
	description="It goes to the vault's trash. Invoices it made stay as they are."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>
