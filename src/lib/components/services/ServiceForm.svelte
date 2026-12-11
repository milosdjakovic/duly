<!--
  ServiceForm: one service (Details · Line text · Client prices). Nothing is written until Save
  (top bar or ⌘S). All services share `services.toml`: Save checks the file hasn't changed since
  it was opened and otherwise asks Reload or Overwrite (which saves this service into the new
  version, leaving the others as they are). `slug: null` adds a service.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { Plus, X } from "@lucide/svelte";
	import {
		commands,
		errorText,
		touches,
		type ServiceDeleteResult,
		type ServiceFile,
	} from "$lib/api";
	import { Button, Combobox, Dialog, Input, Loading, Select, Textarea } from "$lib/ui";
	import { usePlaceholders } from "../placeholders.svelte";
	import { currencyItems } from "$lib/data/countries";

	const placeholders = usePlaceholders("text");
	import ManageButton from "../ManageButton.svelte";
	import {
		badAmounts,
		fromDraft,
		toDraft,
		UNITS,
		type ClientRate,
		type Draft,
		type Service,
	} from "./draft";

	let {
		slug: initialSlug,
		onback,
		ondeleted,
		ondirty,
		onsaving = () => {},
	}: {
		slug: string | null;
		onback: () => void;
		ondeleted: () => void;
		ondirty: (dirty: boolean) => void;
		onsaving?: (saving: boolean) => void;
	} = $props();

	const EMPTY: Service = { slug: "", name: "" };
	// svelte-ignore state_referenced_locally
	let slug = $state(initialSlug);
	let draft = $state<Draft>(toDraft(EMPTY, []));
	let snapshot = $state(JSON.stringify(fromDraft(toDraft(EMPTY, []))));
	let revision = $state<string | null>(null);
	let clients = $state<{ value: string; label: string }[]>([]);
	let taxCodes = $state<{ value: string; label: string }[]>([]);
	let loading = $state(false);
	let saving = $state(false);
	let error = $state("");
	let nameError = $state("");
	let tried = $state(false);
	let conflict = $state(false);
	let changed = $state(false);
	let updated = $state(false);
	let gone = $state(false);
	let updatedTimer: ReturnType<typeof setTimeout> | undefined;
	let confirmDelete = $state(false);
	let inUse = $state<Extract<ServiceDeleteResult, { result: "in_use" }> | null>(null);

	const DEFAULT = "__default__";
	const dirty = $derived(JSON.stringify(fromDraft(draft)) !== snapshot);
	$effect(() => ondirty(dirty));
	$effect(() => onsaving(saving));

	const title = $derived(draft.name.trim() || (slug ? "Service" : "New service"));
	const bad = $derived(badAmounts(draft));
	const currencies = $derived([
		{ value: DEFAULT, label: "The invoice's currency" },
		...currencyItems(),
	]);
	const units = UNITS.map((u) => ({ value: u, label: u }));
	const taxItems = $derived.by(() => {
		const items = [{ value: "", label: "Automatic" }, ...taxCodes];
		if (draft.tax && !taxCodes.some((c) => c.value === draft.tax)) {
			items.push({ value: draft.tax, label: `${draft.tax} (not found)` });
		}
		return items;
	});
	const clientItems = (current: string) => {
		const taken = new Set(draft.prices.map((p) => p.client));
		const items = clients.filter((c) => c.value === current || !taken.has(c.value));
		if (current && !clients.some((c) => c.value === current)) {
			items.push({ value: current, label: `${current} (not found)` });
		}
		return items;
	};

	function show(file: ServiceFile) {
		const service = file.service as Service;
		const prices = file.prices as ClientRate[];
		draft = toDraft(service, prices);
		snapshot = JSON.stringify(fromDraft(toDraft(service, prices)));
		revision = file.revision;
		changed = false;
		gone = false;
	}

	async function open(s: string) {
		loading = true;
		error = "";
		try {
			show(await commands.loadService(s));
		} catch (e) {
			error = errorText(e);
		} finally {
			loading = false;
		}
	}

	async function loadChoices() {
		try {
			const list = await commands.listClients();
			clients = list.filter((c) => !c.problem).map((c) => ({ value: c.slug, label: c.name }));
		} catch {
			clients = [];
		}
		try {
			const state = await commands.loadTax();
			taxCodes = (state.file.codes ?? []).map((c) => ({ value: c.id, label: c.label || c.id }));
		} catch {
			taxCodes = [];
		}
	}

	/** Files changed in the vault (the watcher). */
	export async function outside(paths: string[]) {
		if (touches(paths, "clients/") || touches(paths, "tax.toml")) loadChoices();
		if (saving || loading || !touches(paths, "services.toml")) return;
		const s = slug;
		if (!s) {
			// A new service: the file it will be added to moved on; nothing to show yet.
			revision = (await commands.listServices().catch(() => null))?.revision ?? revision;
			return;
		}
		let file: ServiceFile;
		try {
			file = await commands.loadService(s);
		} catch (e) {
			if ((e as { kind?: string })?.kind === "not_found") gone = true;
			return;
		}
		if (s !== slug) return;
		gone = false;
		if (file.revision === revision) return;
		if (dirty) {
			// Another service changed: this one may be untouched in the file. Keep the revision old
			// so Save asks; the bar says what happened.
			changed = true;
			return;
		}
		show(file);
		updated = true;
		clearTimeout(updatedTimer);
		updatedTimer = setTimeout(() => (updated = false), 4000);
	}

	onMount(async () => {
		loadChoices();
		if (slug) open(slug);
		else {
			try {
				revision = (await commands.listServices()).revision;
			} catch (e) {
				error = errorText(e);
			}
		}
	});

	/** Called by the top bar's Save (Services owns the bar) and by ⌘S. Resolves `true` when saved. */
	export async function save(overwrite = false): Promise<boolean> {
		if (saving) return false;
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		tried = true;
		nameError = draft.name.trim() ? "" : "A service needs a name.";
		if (nameError || bad.rate || Object.keys(bad.prices).length) return false;
		saving = true;
		error = "";
		try {
			// Overwrite: save this service into the file as it is now (the others stay as they are).
			const base = overwrite ? (await commands.listServices()).revision : revision;
			const { service, prices } = fromDraft(draft);
			const result = await commands.saveService(
				slug,
				service as never,
				prices as never,
				base ?? "none",
			);
			if (result.result === "changed_on_disk") {
				conflict = true;
				return false;
			}
			slug = result.slug;
			conflict = false;
			changed = false;
			await open(result.slug);
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!slug) return;
		confirmDelete = false;
		try {
			const result = await commands.deleteService(slug, revision ?? "none");
			if (result.result === "in_use") inUse = result;
			else if (result.result === "changed_on_disk") conflict = true;
			else ondeleted();
		} catch (e) {
			error = errorText(e);
		}
	}

	function addPrice() {
		draft.prices.push({
			base: { client: "", service: draft.base.slug },
			client: "",
			rate: "",
			currency: "",
		});
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			save();
		}
	}
</script>

<svelte:window {onkeydown} />

{#snippet sectionHead(id: string, text: string, hint?: string)}
	<div class="flex flex-col gap-1">
		<h3 {id} class="text-base font-semibold">{text}</h3>
		{#if hint}<p class="text-sm text-muted-foreground">{hint}</p>{/if}
	</div>
{/snippet}

<div class="flex flex-col gap-8">
	<div class="flex items-center gap-3">
		<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">{title}</h2>
	</div>

	{#if gone}
		<div
			role="alert"
			class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
		>
			<p class="min-w-0 flex-1">This service was removed from services.toml outside the app.</p>
			<Button variant="secondary" onclick={onback}>Close</Button>
			<Button onclick={() => save(true)}>Save to put it back</Button>
		</div>
	{:else if changed}
		<div
			role="alert"
			class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
		>
			<p class="min-w-0 flex-1">services.toml changed outside the app. Your edits aren't saved.</p>
			<Button variant="secondary" onclick={() => (changed = false)}>Keep editing</Button>
			<Button variant="secondary" onclick={() => slug && open(slug)}>Load the new version</Button>
		</div>
	{:else if updated}
		<p role="status" class="text-sm text-muted-foreground">Updated from the file.</p>
	{/if}

	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}

	{#if loading}
		<Loading />
	{:else}
		<section aria-labelledby="sv-details" class="flex flex-col gap-4">
			{@render sectionHead("sv-details", "Details")}
			<div class="grid gap-4 sm:grid-cols-2">
				<Input
					label="Name"
					autofocus
					bind:value={draft.name}
					error={nameError}
					description="For you, in lists. The invoice line uses the line text below."
				/>
				<Combobox
					label="Unit"
					items={units}
					bind:value={draft.unit}
					allowCustom
					placeholder="Choose or type a unit"
				/>
				<Input
					label="Rate"
					inputmode="decimal"
					bind:value={draft.rate}
					error={tried ? bad.rate : ""}
					description="Per unit. Empty: you type the price on each invoice."
				/>
				<Combobox
					label="Currency"
					items={currencies}
					value={draft.currency || DEFAULT}
					onchange={(v) => (draft.currency = v === DEFAULT ? "" : v)}
				/>
				<Select
					label="Tax"
					items={taxItems}
					value={draft.tax}
					onchange={(v) => (draft.tax = v)}
					description="Automatic: the client's or your company's code."
				/>
				<div class="sm:pt-5"><ManageButton tab="tax">Manage tax codes</ManageButton></div>
			</div>
		</section>

		<section aria-labelledby="sv-line" class="flex flex-col gap-4">
			{@render sectionHead(
				"sv-line",
				"Line text",
				"What the invoice line says. Empty: the name. Can use {{period.start}} and {{period.end}}.",
			)}
			<Textarea
				aria-label="Line text"
				bind:value={draft.description}
				placeholder={draft.name}
				placeholders={placeholders.items}
			/>
		</section>

		<section aria-labelledby="sv-prices" class="flex flex-col gap-4">
			{@render sectionHead(
				"sv-prices",
				"Client prices",
				"Clients who pay a different rate for this service.",
			)}
			{#each draft.prices as price, i (i)}
				<div
					class="grid items-start gap-3 sm:grid-cols-[1fr_10rem_10rem_auto]"
					role="group"
					aria-label="Client price {i + 1}"
				>
					<Combobox
						aria-label="Client"
						items={clientItems(price.client)}
						bind:value={price.client}
						placeholder="Choose a client"
					/>
					<Input
						aria-label="Their rate"
						inputmode="decimal"
						bind:value={price.rate}
						placeholder={draft.rate}
						error={tried ? (bad.prices[i] ?? "") : ""}
					/>
					<Combobox
						aria-label="Their currency"
						items={[{ value: DEFAULT, label: draft.currency || "Same" }, ...currencyItems()]}
						value={price.currency || DEFAULT}
						onchange={(v) => (price.currency = v === DEFAULT ? "" : v)}
					/>
					<Button
						icon
						variant="danger"
						aria-label="Remove client price {i + 1}"
						onclick={() => draft.prices.splice(i, 1)}
					>
						<X />
					</Button>
				</div>
			{/each}
			<div>
				<Button variant="secondary" onclick={addPrice} disabled={clients.length === 0}>
					<Plus />New client price
				</Button>
				{#if clients.length === 0}
					<p class="mt-2 text-sm text-muted-foreground">Add clients first, in Clients.</p>
				{/if}
			</div>
		</section>

		{#if slug}
			<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
				<Button variant="danger" onclick={() => (confirmDelete = true)}>Delete service</Button>
			</section>
		{/if}
	{/if}
</div>

<Dialog
	bind:open={conflict}
	title="services.toml changed elsewhere"
	description="The price list changed since you opened this service, maybe on another computer or in a text editor."
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => slug && ((conflict = false), open(slug))}>
			Reload and lose my changes
		</Button>
		<Button onclick={() => save(true)}>Overwrite with mine</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={confirmDelete}
	title="Delete {title}?"
	description="It and its client prices are removed from services.toml. Invoices keep their own copy of their lines."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={inUse !== null}
	title="{title} is still in use"
	description="Nothing was deleted. These schedules bill it, so it stays."
	onclose={() => (inUse = null)}
>
	{#if inUse}
		<ul class="list-disc pl-5 text-sm">
			{#each inUse.schedules as path (path)}<li>{path}</li>{/each}
		</ul>
	{/if}
</Dialog>
