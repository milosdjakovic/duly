<!--
  ClientForm: one client on one scrolling page (Details · IDs · Invoice email · Invoice settings
  for this client · More fields). Nothing is written until Save (top bar or ⌘S); Save checks the
  file hasn't changed since it was opened and otherwise asks Reload or Overwrite. Empty fields use
  my defaults, and the form says which. `slug: null` adds a client; the file is created on Save.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { ChevronRight, X } from "@lucide/svelte";
	import {
		commands,
		errorText,
		touches,
		type ClientDeleteResult,
		type ClientFile,
		type ClientOptions,
		type ClientPrice,
		type FormatExample,
		type Language,
	} from "$lib/api";
	import {
		Button,
		Checkbox,
		Combobox,
		Dialog,
		Input,
		Loading,
		Select,
		TagInput,
		Textarea,
	} from "$lib/ui";
	import { countryItems, currencyItems, languageName } from "$lib/data/countries";
	import { formatMoney } from "$lib/money";
	import CustomFieldList from "../record/CustomFieldList.svelte";
	import IdList from "../record/IdList.svelte";
	import ManageButton from "../ManageButton.svelte";
	import { fromDraft, hasSettings, toDraft, type Client, type Draft } from "./draft";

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

	// svelte-ignore state_referenced_locally
	let slug = $state(initialSlug);
	let draft = $state<Draft>(toDraft({ name: "" }));
	let snapshot = $state(JSON.stringify(fromDraft(toDraft({ name: "" }))));
	let revision = $state<string | null>(null);
	let options = $state<ClientOptions>({ companies: [], default_company: null });
	let showCopies = $state(false);
	let settingsOpen = $state(false);
	let loading = $state(false);
	let saving = $state(false);
	let error = $state("");
	let nameError = $state("");
	let daysError = $state("");
	let conflict = $state(false);
	// The file changed outside the app, as in the company form (VAULT-11…14).
	let changed = $state(false);
	let updated = $state(false);
	let gone = $state(false);
	let updatedTimer: ReturnType<typeof setTimeout> | undefined;
	let confirmDelete = $state(false);
	let inUse = $state<Extract<ClientDeleteResult, { result: "in_use" }> | null>(null);
	let taxCodes = $state<{ value: string; label: string }[]>([]);
	let prices = $state<ClientPrice[]>([]);
	let blocks = $state<{ slug: string; title: string; auto: boolean; applies: boolean }[]>([]);
	let blocksAsked = 0;
	let languages = $state<Language[]>([]);
	let example = $state<FormatExample | null>(null);
	let exampleAsked = 0;

	const countries = countryItems();
	const DEFAULT = "__default__";

	// Text typed in an address or tag field but not added yet counts as a change too.
	let pending = $state({ to: "", cc: "", bcc: "", tags: "" });
	const dirty = $derived(
		JSON.stringify(fromDraft(draft)) !== snapshot ||
			Object.values(pending).some((t) => t.trim() !== ""),
	);
	$effect(() => ondirty(dirty));
	$effect(() => onsaving(saving));

	const title = $derived(draft.name.trim() || (slug ? "Client" : "New client"));

	// The company that bills this client, and so the defaults its empty fields fall back to.
	const company = $derived(
		options.companies.find((c) => c.slug === (draft.identity || options.default_company)) ?? null,
	);
	const defaultCompany = $derived(
		options.companies.find((c) => c.slug === options.default_company) ?? null,
	);
	// "Billed from" only when there's a choice, or the file names a company that isn't the only one.
	const showBilledFrom = $derived(
		options.companies.length > 1 ||
			(draft.identity !== "" && !options.companies.some((c) => c.slug === draft.identity)),
	);
	const companyItems = $derived.by(() => {
		const items = options.companies.map((c) => ({ value: c.slug, label: c.name }));
		// "" follows whichever company is the default, now and later.
		items.unshift({
			value: "",
			label: defaultCompany ? `Default company (${defaultCompany.name})` : "Default company",
		});
		if (draft.identity && !options.companies.some((c) => c.slug === draft.identity)) {
			items.push({ value: draft.identity, label: `${draft.identity} (not found)` });
		}
		return items;
	});
	const currencies = $derived([
		{
			value: DEFAULT,
			label: company?.currency ? `Company default (${company.currency})` : "Company default",
		},
		...currencyItems(),
	]);
	const daysHint = $derived(
		company?.terms_days != null
			? `Empty: ${company.terms_days} days, your default.`
			: "Empty: your default terms.",
	);

	async function open(s: string) {
		loading = true;
		error = "";
		try {
			show(await commands.loadClient(s));
		} catch (e) {
			error = errorText(e);
		} finally {
			loading = false;
		}
	}

	function show(file: ClientFile) {
		const client = file.client as Client;
		draft = toDraft(client);
		snapshot = JSON.stringify(fromDraft(toDraft(client)));
		revision = file.revision;
		showCopies = draft.cc.length > 0 || draft.bcc.length > 0;
		settingsOpen = hasSettings(draft);
		changed = false;
		gone = false;
	}

	async function loadTax() {
		try {
			const state = await commands.loadTax();
			taxCodes = (state.file.codes ?? []).map((c) => ({ value: c.id, label: c.label || c.id }));
		} catch {
			taxCodes = [];
		}
	}
	const taxItems = $derived.by(() => {
		const items = [{ value: "", label: "Automatic" }, ...taxCodes];
		if (draft.tax && !taxCodes.some((c) => c.value === draft.tax)) {
			items.push({ value: draft.tax, label: `${draft.tax} (not found)` });
		}
		return items;
	});
	async function loadLanguages() {
		try {
			languages = await commands.languages();
		} catch {
			languages = [];
		}
	}
	const languageItems = $derived.by(() => {
		const items = [{ value: "", label: "Your default" }];
		for (const l of languages) {
			items.push({ value: l.code, label: languageName(l.code) });
		}
		const own = draft.language.trim();
		if (own && !languages.some((l) => l.code === own.toLowerCase())) {
			items.push({ value: own, label: `${languageName(own)}, words in English` });
		}
		return items;
	});
	// How a date and an amount will print, from Rust, as the formats are typed.
	$effect(() => {
		const asked = ++exampleAsked;
		const { language, dateFormat, numberFormat } = draft;
		commands
			.formatExample(language, dateFormat, numberFormat)
			.then((e) => asked === exampleAsked && (example = e))
			.catch(() => asked === exampleAsked && (example = null));
	});

	async function loadPrices() {
		if (!slug) return;
		try {
			prices = await commands.clientPrices(slug);
		} catch {
			prices = [];
		}
	}

	// Which automatic blocks apply follows the form as it's typed (country, company, currency, tags).
	$effect(() => {
		const client = fromDraft(draft);
		const asked = ++blocksAsked;
		commands
			.blocksForClient(slug ?? null, client as never)
			.then((rows) => {
				if (asked === blocksAsked) blocks = rows;
			})
			.catch(() => {
				if (asked === blocksAsked) blocks = [];
			});
	});
	const automatic = $derived(blocks.filter((b) => b.applies));
	/** Left out, but not automatic for them now (e.g. after a country change): shown to take back. */
	const leftOut = $derived(draft.exclude.filter((s) => !automatic.some((b) => b.slug === s)));
	const addable = $derived(
		blocks
			.filter((b) => !b.applies && !draft.blocks.includes(b.slug))
			.map((b) => ({ value: b.slug, label: b.title || b.slug })),
	);
	const blockTitle = (s: string) => {
		const b = blocks.find((x) => x.slug === s);
		return b ? b.title || s : `${s} (not found)`;
	};
	function leaveOut(s: string, out: boolean) {
		if (out && !draft.exclude.includes(s)) draft.exclude.push(s);
		if (!out) draft.exclude = draft.exclude.filter((x) => x !== s);
	}

	async function loadOptions() {
		try {
			options = await commands.clientOptions();
		} catch {
			// Without them the form still works: no company choice, no default hints.
			return;
		}
		// A new client, with several companies: the default one, written to the file, so a later
		// change of default doesn't move this client (notes, round 1).
		if (!slug && !draft.identity && options.companies.length > 1 && options.default_company) {
			const preset = toDraft(fromDraft(draft));
			preset.identity = options.default_company;
			const untouched = !dirty;
			draft.identity = options.default_company;
			if (untouched) snapshot = JSON.stringify(fromDraft(preset));
		}
	}

	/** Files changed in the vault (the watcher). The app's own saves come back with the revision
	 * the form already has, so they change nothing. */
	export async function outside(paths: string[]) {
		if (touches(paths, "identities/") || touches(paths, "vault.toml")) loadOptions();
		if (touches(paths, "tax.toml")) loadTax();
		if (touches(paths, "templates/pdf/labels/")) loadLanguages();
		if (touches(paths, "services.toml")) loadPrices();
		const s = slug;
		if (!s || saving || loading || !touches(paths, `clients/${s}.toml`)) return;
		let file: ClientFile;
		try {
			file = await commands.loadClient(s);
		} catch (e) {
			if ((e as { kind?: string })?.kind === "not_found") gone = true;
			return;
		}
		if (s !== slug) return;
		gone = false;
		if (file.revision === revision) return;
		if (dirty) {
			changed = true;
			return;
		}
		show(file);
		updated = true;
		clearTimeout(updatedTimer);
		updatedTimer = setTimeout(() => (updated = false), 4000);
	}

	async function loadNewVersion() {
		changed = false;
		if (slug) await open(slug);
	}

	onMount(() => {
		if (slug) open(slug);
		loadOptions();
		loadTax();
		loadPrices();
		loadLanguages();
	});

	/** Called by the top bar's Save (Clients owns the bar) and by ⌘S. Resolves `true` when saved. */
	export async function save(overwrite = false): Promise<boolean> {
		if (saving) return false;
		// Adds what's typed in an address or tag field (it adds itself on leaving the field).
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		nameError = draft.name.trim() ? "" : "A client needs a name.";
		const days = draft.days.trim();
		daysError =
			days === "" || (/^\d+$/.test(days) && Number(days) <= 3650)
				? ""
				: "Enter a whole number of days, up to 3650.";
		if (daysError) settingsOpen = true;
		if (nameError || daysError) return false;
		saving = true;
		error = "";
		try {
			const result = await commands.saveClient(
				slug,
				fromDraft(draft) as never,
				overwrite ? null : revision,
			);
			if (result.result === "changed_on_disk") {
				conflict = true;
				return false;
			}
			slug = result.slug;
			conflict = false;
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
			const result = await commands.deleteClient(slug);
			if (result.result === "in_use") inUse = result;
			else ondeleted();
		} catch (e) {
			error = errorText(e);
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			save();
		}
	}

	const printItems = [
		{ value: "", label: "Not printed" },
		{ value: "to", label: "With the client's details" },
		{ value: "before_lines", label: "Before the lines" },
		{ value: "after_lines", label: "After the lines" },
		{ value: "footer", label: "In the footer" },
	];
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
			<p class="min-w-0 flex-1">This client's file was deleted or moved outside the app.</p>
			<Button variant="secondary" onclick={onback}>Close</Button>
			<Button onclick={() => save(true)}>Save to put it back</Button>
		</div>
	{:else if changed}
		<div
			role="alert"
			class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
		>
			<p class="min-w-0 flex-1">This client changed outside the app. Your edits aren't saved.</p>
			<Button variant="secondary" onclick={() => (changed = false)}>Keep editing</Button>
			<Button variant="secondary" onclick={loadNewVersion}>Load the new version</Button>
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
		<section aria-labelledby="cl-details" class="flex flex-col gap-4">
			{@render sectionHead("cl-details", "Details")}
			<div class="grid gap-4 sm:grid-cols-2">
				<Input
					label="Name"
					autofocus
					bind:value={draft.name}
					error={nameError}
					description="As it appears on invoices, e.g. the legal name."
				/>
				<Combobox
					label="Country"
					items={countries}
					bind:value={draft.country}
					placeholder="Choose a country"
				/>
				<Textarea
					label="Address"
					bind:value={draft.address}
					description="One line per row, printed as you type it."
				/>
				<div class="flex flex-col gap-4">
					<Combobox
						label="Currency"
						items={currencies}
						value={draft.currency || DEFAULT}
						onchange={(v) => (draft.currency = v === DEFAULT ? "" : v)}
					/>
					{#if showBilledFrom}
						<Select
							label="Billed from"
							items={companyItems}
							value={draft.identity}
							onchange={(v) => (draft.identity = v)}
						/>
					{/if}
				</div>
				<TagInput
					class="sm:col-span-2"
					label="Tags"
					bind:values={draft.tags}
					bind:pending={pending.tags}
					description="For finding and grouping clients, e.g. retainer. Enter adds one."
				/>
			</div>
		</section>

		<section aria-labelledby="cl-ids" class="flex flex-col gap-4">
			{@render sectionHead(
				"cl-ids",
				"IDs",
				"Their registration, tax and VAT numbers, printed in this order. Any label works.",
			)}
			<IdList bind:ids={draft.ids} country={draft.country} />
		</section>

		<section aria-labelledby="cl-email" class="flex flex-col gap-4">
			{@render sectionHead(
				"cl-email",
				"Invoice email",
				"Who gets their invoices. Type an address and press Enter.",
			)}
			<TagInput
				label="To"
				type="email"
				bind:values={draft.to}
				bind:pending={pending.to}
				placeholder="name@example.com"
			/>
			{#if showCopies}
				<TagInput label="Cc" type="email" bind:values={draft.cc} bind:pending={pending.cc} />
				<TagInput
					label="Bcc"
					type="email"
					bind:values={draft.bcc}
					bind:pending={pending.bcc}
					description="Gets a copy without the others seeing it."
				/>
			{:else}
				<div>
					<Button variant="secondary" onclick={() => (showCopies = true)}>Add copy</Button>
				</div>
			{/if}
		</section>

		<details
			class="group flex flex-col gap-4 rounded-xl border border-border p-4"
			bind:open={settingsOpen}
		>
			<summary
				class="flex cursor-default list-none items-center gap-2 rounded-md outline-none focus-visible:ring-3 focus-visible:ring-ring/50 [&::-webkit-details-marker]:hidden"
			>
				<ChevronRight
					class="size-4 text-muted-foreground transition-transform duration-150 group-open:rotate-90"
					aria-hidden="true"
				/>
				<span class="flex flex-col">
					<span class="text-base font-semibold">Invoice settings for this client</span>
					<span class="text-sm text-muted-foreground">
						Only what differs from your usual invoices. Empty fields use your defaults.
					</span>
				</span>
			</summary>
			<div class="mt-4 grid gap-4 sm:grid-cols-2">
				<Input
					label="Payment terms (days)"
					inputmode="numeric"
					bind:value={draft.days}
					placeholder={company?.terms_days != null ? String(company.terms_days) : ""}
					error={daysError}
					description={daysHint}
				/>
				<div class="flex flex-col gap-3">
					<Checkbox label="Their own invoice numbers" bind:checked={draft.ownNumbers} />
					{#if draft.ownNumbers}
						<Input
							label="Prefix"
							bind:value={draft.prefix}
							description="Their invoices are counted separately, e.g. EX-1/2026."
						/>
					{:else}
						<p class="text-sm text-muted-foreground">
							{#if company?.per_client}
								Off: {company.name} numbers invoices per client, so this client needs a prefix before
								an invoice can be sent.
							{:else}
								Off: numbered with {company ? company.name : "your company"}'s other invoices.
							{/if}
						</p>
					{/if}
				</div>
				<Select
					label="Tax"
					items={taxItems}
					value={draft.tax}
					onchange={(v) => (draft.tax = v)}
					description="Automatic: your company's code, or the one for their country."
				/>
				<div class="sm:pt-5"><ManageButton tab="tax">Manage tax codes</ManageButton></div>
				<Select
					label="Language"
					items={languageItems}
					value={draft.language}
					onchange={(v) => (draft.language = v)}
					description="Of what they receive: the PDF's words and the email. Another language comes from templates/pdf/labels in the vault."
				/>
				<div></div>
				<Input
					label="Date format"
					bind:value={draft.dateFormat}
					placeholder="DD/MM/YYYY"
					description={example
						? `Prints ${example.date}. Empty: your default.`
						: "Empty: your default."}
				/>
				<Input
					label="Number format"
					bind:value={draft.numberFormat}
					placeholder="1,234.56"
					error={example?.problem ?? ""}
					description={example
						? `Prints ${example.amount}. Write 1234.56 as they read it. Empty: their language's.`
						: "Write 1234.56 as they read it. Empty: their language's."}
				/>
				<div class="sm:col-span-2">
					<Textarea
						label="Note on their invoices"
						bind:value={draft.notes}
						description="Printed after the lines, after any invoice blocks there."
					/>
				</div>
			</div>
		</details>

		{#if prices.length}
			<section aria-labelledby="cl-prices" class="flex flex-col gap-4">
				{@render sectionHead(
					"cl-prices",
					"Their prices",
					"What they pay instead of your usual rates. Change them on the service, in Services.",
				)}
				<ul class="flex flex-col divide-y divide-border rounded-xl border border-border text-sm">
					{#each prices as price (price.service)}
						<li class="flex items-center justify-between gap-4 px-4 py-2.5">
							<span>{price.service_name}</span>
							<span class="text-muted-foreground">
								{price.rate != null
									? formatMoney(price.rate, price.currency)
									: "Typed on each line"}{price.unit ? ` per ${price.unit}` : ""}
							</span>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		<section aria-labelledby="cl-blocks" class="flex flex-col gap-4">
			{@render sectionHead(
				"cl-blocks",
				"Invoice blocks",
				"Reusable content on their invoices, like payment instructions. Each invoice can still change them before it's sent.",
			)}
			{#if blocks.length === 0 && draft.blocks.length === 0}
				<p class="text-sm text-muted-foreground">No blocks yet.</p>
			{/if}
			{#if automatic.length}
				<div class="flex flex-col gap-2" role="group" aria-label="Automatic for them">
					<p class="text-sm font-medium">Automatic for them</p>
					{#each automatic as b (b.slug)}
						<Checkbox
							label={b.title || b.slug}
							checked={!draft.exclude.includes(b.slug)}
							onchange={(on: boolean) => leaveOut(b.slug, !on)}
						/>
					{/each}
				</div>
			{/if}
			{#if leftOut.length}
				<div class="flex flex-col gap-1">
					<p class="text-sm font-medium">Left out</p>
					<ul class="flex flex-col gap-1" aria-label="Left out">
						{#each leftOut as s (s)}
							<li class="flex items-center gap-2 text-sm">
								<span class="min-w-0 flex-1 clip-end text-muted-foreground">{blockTitle(s)}</span>
								<Button
									icon
									variant="tertiary"
									aria-label="Put back {blockTitle(s)}"
									onclick={() => leaveOut(s, false)}
								>
									<X />
								</Button>
							</li>
						{/each}
					</ul>
				</div>
			{/if}
			{#if draft.blocks.length}
				<ul class="flex flex-col gap-1" aria-label="Also on their invoices">
					{#each draft.blocks as s, i (i)}
						<li class="flex items-center gap-2 text-sm">
							<span class="min-w-0 flex-1 clip-end">{blockTitle(s)}</span>
							<Button
								icon
								variant="danger"
								aria-label="Remove {blockTitle(s)}"
								onclick={() => draft.blocks.splice(i, 1)}
							>
								<X />
							</Button>
						</li>
					{/each}
				</ul>
			{/if}
			<div class="flex flex-wrap items-end gap-2">
				{#if addable.length}
					<Select
						class="min-w-64"
						label="Add a block"
						items={addable}
						value=""
						placeholder="Choose a block"
						onchange={(v: string) => v && draft.blocks.push(v)}
					/>
				{/if}
				<ManageButton tab="blocks">Manage blocks</ManageButton>
			</div>
		</section>

		<section aria-labelledby="cl-custom" class="flex flex-col gap-4">
			{@render sectionHead(
				"cl-custom",
				"More fields",
				"Anything else about this client, like a PO number. Each field can be used in emails and file names.",
			)}
			<CustomFieldList bind:fields={draft.custom} owner="client" places={printItems} />
		</section>

		{#if slug}
			<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
				<Button variant="danger" onclick={() => (confirmDelete = true)}>Delete client</Button>
			</section>
		{/if}
	{/if}
</div>

<Dialog
	bind:open={conflict}
	title="This client changed elsewhere"
	description="Its file changed since you opened it, maybe on another computer or in a text editor."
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
	description="Its file moves to the vault's trash."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={inUse !== null}
	title="{title} is still in use"
	description="Nothing was deleted. These name the client, so it stays."
	onclose={() => (inUse = null)}
>
	{#if inUse}
		<ul class="list-disc pl-5 text-sm">
			{#if inUse.invoices}
				<li>{inUse.invoices} {inUse.invoices === 1 ? "invoice" : "invoices"}</li>
			{/if}
			{#each inUse.others as path (path)}<li>{path}</li>{/each}
		</ul>
	{/if}
</Dialog>
