<!--
  CompanyForm: one company, all of it on one scrolling page (Details · IDs · Logo and signature ·
  Bank accounts · Invoice numbers · More fields). Nothing is written until Save (top bar or ⌘S).
  Save checks the file hasn't changed since it was opened; if it has, asks Reload or Overwrite.
  `slug: null` adds a company; its folder is created by the first Save.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { ArrowDown, ArrowUp, Plus, X } from "@lucide/svelte";
	import {
		commands,
		errorText,
		pickImage,
		touches,
		type CompanyFile,
		type DeleteResult,
		type ImageChange,
	} from "$lib/api";
	import { Button, Checkbox, Combobox, Dialog, Input, Loading, Select, Textarea } from "$lib/ui";
	import { formatMoney, moneyInput, parseMoney } from "$lib/money";
	import { countryItems, countryName, currencyItems } from "$lib/data/countries";
	import ManageButton from "../ManageButton.svelte";
	import type { TaxCode, TaxFile } from "../tax/draft";
	import CustomFieldList from "../record/CustomFieldList.svelte";
	import IdList from "../record/IdList.svelte";
	import {
		ACCOUNT_PRESETS,
		fromDraft,
		numberFormats,
		toDraft,
		usedFor,
		type Draft,
		type Identity,
		type Threshold,
	} from "./draft";

	let {
		slug: initialSlug,
		year,
		onback,
		ondeleted,
		ondirty,
		onsaving = () => {},
	}: {
		slug: string | null;
		year: number;
		onback: () => void;
		ondeleted: () => void;
		ondirty: (dirty: boolean) => void;
		onsaving?: (saving: boolean) => void;
	} = $props();

	type Images = { logo: ImageChange; signature: ImageChange };
	const KEEP: Images = { logo: { action: "keep" }, signature: { action: "keep" } };

	// svelte-ignore state_referenced_locally
	let slug = $state(initialSlug);
	let draft = $state<Draft>(toDraft({ name: "" }));
	let snapshot = $state(JSON.stringify(fromDraft(toDraft({ name: "" }))));
	let revision = $state<string | null>(null);
	let isDefault = $state(false);
	let images = $state<Images>({ ...KEEP });
	let previews = $state<{ logo: string | null; signature: string | null }>({
		logo: null,
		signature: null,
	});
	let loading = $state(false);
	let saving = $state(false);
	let error = $state("");
	let nameError = $state("");
	let conflict = $state(false);
	// The file changed outside the app: with unsaved edits a bar asks (`changed`); without, the new
	// values load and a note says so (`updated`). `gone`: the file was deleted or moved.
	let changed = $state(false);
	let updated = $state(false);
	let gone = $state(false);
	let updatedTimer: ReturnType<typeof setTimeout> | undefined;
	let confirmDelete = $state(false);
	let inUse = $state<Extract<DeleteResult, { result: "in_use" }> | null>(null);

	const countries = countryItems();
	const currencies = currencyItems();
	const formats = $derived(numberFormats(draft.prefix, year));
	const dirty = $derived(
		JSON.stringify(fromDraft(draft)) !== snapshot ||
			images.logo.action !== "keep" ||
			images.signature.action !== "keep",
	);
	$effect(() => ondirty(dirty));
	$effect(() => onsaving(saving));

	const title = $derived(draft.name.trim() || (slug ? "Company" : "New company"));

	async function open(s: string) {
		loading = true;
		error = "";
		try {
			show(await commands.loadCompany(s));
		} catch (e) {
			error = errorText(e);
		} finally {
			loading = false;
		}
	}

	function show(file: CompanyFile) {
		const s = file.slug;
		{
			const identity = file.identity as Identity;
			draft = toDraft(identity);
			snapshot = JSON.stringify(fromDraft(toDraft(identity)));
			revision = file.revision;
			isDefault = file.is_default;
			images = { ...KEEP };
			previews = { logo: null, signature: null };
			for (const kind of ["logo", "signature"] as const) {
				const file = identity[kind];
				if (file) {
					commands
						.companyImage(s, file)
						.then((url) => (previews[kind] = url))
						.catch(() => (previews[kind] = null));
				}
			}
		}
		changed = false;
		gone = false;
	}

	/** Files changed in the vault (the watcher). The app's own saves come back with the revision
	 * the form already has, so they change nothing. */
	export async function outside(paths: string[]) {
		if (touches(paths, "tax.toml")) loadTax();
		const s = slug;
		if (!s || saving || loading || !touches(paths, `identities/${s}/`)) return;
		let file: CompanyFile;
		try {
			file = await commands.loadCompany(s);
		} catch (e) {
			// Deleted or moved: say so. Unreadable for now: the list shows it; the form stays.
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

	// Tax: the codes to pick from, and the threshold the app knows for the company's country.
	let taxCodes = $state<{ value: string; label: string }[]>([]);
	let taxFile = $state<{ file: TaxFile; revision: string } | null>(null);
	let taxPresetCodes = $state<TaxCode[]>([]);
	let taxRows = $state<{ country: string | null; code: string | null }[]>([]);
	let taxLoads = $state(0);
	let countryThreshold = $state<Threshold | null>(null);
	let amountError = $state("");
	let monthsError = $state("");
	async function loadTax() {
		try {
			const state = await commands.loadTax();
			taxFile = { file: state.file as TaxFile, revision: state.revision };
			taxCodes = (state.file.codes ?? []).map((c) => ({ value: c.id, label: c.label || c.id }));
		} catch {
			taxFile = null;
			taxCodes = [];
		}
		taxLoads++;
	}
	// Who gets which code, as the form stands (Rust works it out; nothing is saved).
	$effect(() => {
		void taxLoads;
		const args = [
			draft.tax || null,
			draft.taxAbroad || null,
			draft.country || null,
			slug ?? null,
		] as const;
		commands
			.taxForCompany(...args)
			.then((rows) => (taxRows = rows))
			.catch(() => (taxRows = []));
	});
	const codeLabel = (id: string | null) =>
		id === null ? "No tax code" : (taxCodes.find((c) => c.value === id)?.label ?? id);
	const rowLabel = (country: string | null) =>
		country
			? `Clients in ${countryName(country)}`
			: taxRows.length > 1
				? "Clients elsewhere"
				: "Every client";
	/** Copies a preset into tax.toml now (shared by all companies), so it can be picked here. */
	async function addPreset(code: TaxCode) {
		if (!taxFile) return;
		error = "";
		try {
			const codes = [...(taxFile.file.codes ?? []), code];
			const result = await commands.saveTax({ ...taxFile.file, codes } as never, taxFile.revision);
			if (result.result === "changed_on_disk")
				error = "tax.toml changed outside the app. Try again.";
		} catch (e) {
			error = errorText(e);
		}
		await loadTax();
	}
	$effect(() => {
		const country = draft.country || null;
		commands
			.taxPresets(country)
			.then((p) => {
				countryThreshold = (p.threshold as Threshold | null) ?? null;
				taxPresetCodes = p.codes.map((c) => c.code as TaxCode);
			})
			.catch(() => {
				countryThreshold = null;
				taxPresetCodes = [];
			});
	});
	/** "Clients in Serbia", or "Clients at home" while the company has no country. */
	const homeLabel = $derived(
		draft.country ? `Clients in ${countryName(draft.country)}` : "Clients at home",
	);
	const abroadItems = $derived.by(() => {
		const items = [
			{
				value: "",
				label: draft.country ? `Same as in ${countryName(draft.country)}` : "Same as at home",
			},
			...taxCodes,
		];
		if (draft.taxAbroad && !taxCodes.some((c) => c.value === draft.taxAbroad)) {
			items.push({ value: draft.taxAbroad, label: `${draft.taxAbroad} (not found)` });
		}
		return items;
	});
	const taxItems = $derived.by(() => {
		const items = [{ value: "", label: "Automatic: by the tax rules" }, ...taxCodes];
		if (draft.tax && !taxCodes.some((c) => c.value === draft.tax)) {
			items.push({ value: draft.tax, label: `${draft.tax} (not found)` });
		}
		return items;
	});
	const windowItems = $derived.by(() => {
		const items = [
			{ value: "rolling", label: "Any months in a row" },
			{ value: "calendar-year", label: "A calendar year" },
		];
		if (draft.thresholdWindow && !items.some((i) => i.value === draft.thresholdWindow)) {
			items.push({ value: draft.thresholdWindow, label: draft.thresholdWindow });
		}
		return items;
	});
	function watchThreshold(on: boolean) {
		draft.watch = on;
		if (!on || draft.thresholdAmount || draft.thresholdWindow) return;
		const t = countryThreshold;
		draft.thresholdAmount = t ? moneyInput(t.amount, t.currency) : "";
		draft.thresholdCurrency = t?.currency ?? draft.default_currency;
		draft.thresholdWindow = t?.window ?? "rolling";
		draft.thresholdMonths = t?.months != null ? String(t.months) : "12";
	}

	onMount(() => {
		if (slug) open(slug);
		loadTax();
	});

	/** Called by the top bar's Save (Companies owns the bar) and by ⌘S. */
	/** Resolves `true` when the company was saved. */
	export async function save(overwrite = false): Promise<boolean> {
		if (saving) return false;
		nameError = draft.name.trim() ? "" : "A company needs a name.";
		// Watching a threshold needs its amount; months, when shown, are a whole number.
		amountError =
			draft.watch && parseMoney(draft.thresholdAmount, draft.thresholdCurrency) == null
				? "Enter an amount, like 8000000."
				: "";
		monthsError =
			draft.watch &&
			draft.thresholdWindow === "rolling" &&
			draft.thresholdMonths.trim() !== "" &&
			!/^[1-9]\d*$/.test(draft.thresholdMonths.trim())
				? "Enter a number of months, like 12."
				: "";
		if (nameError || amountError || monthsError) return false;
		saving = true;
		error = "";
		try {
			const result = await commands.saveCompany(
				slug,
				fromDraft(draft) as never,
				overwrite ? null : revision,
				images,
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

	async function chooseImage(kind: "logo" | "signature") {
		error = "";
		const source = await pickImage(kind === "logo" ? "Choose a logo" : "Choose a signature");
		if (!source) return;
		try {
			previews[kind] = await commands.imagePreview(source);
			images[kind] = { action: "replace", source };
		} catch (e) {
			error = errorText(e);
		}
	}

	function removeImage(kind: "logo" | "signature") {
		images[kind] = { action: "remove" };
		previews[kind] = null;
	}

	async function makeDefault() {
		if (!slug) return;
		try {
			await commands.makeDefaultCompany(slug);
			isDefault = true;
		} catch (e) {
			error = errorText(e);
		}
	}

	async function remove() {
		if (!slug) return;
		confirmDelete = false;
		try {
			const result = await commands.deleteCompany(slug);
			if (result.result === "in_use") inUse = result;
			else ondeleted();
		} catch (e) {
			error = errorText(e);
		}
	}

	function addAccount(preset: (typeof ACCOUNT_PRESETS)[number]) {
		draft.payment_accounts.push({
			id: "", // given on save, from the first currency
			currencies: [...preset.currencies],
			fields: preset.fields.map((label) => ({ label, value: "" })),
		});
	}

	function move<T>(list: T[], from: number, to: number) {
		if (to < 0 || to >= list.length) return;
		const [item] = list.splice(from, 1);
		list.splice(to, 0, item);
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			save();
		}
	}

	const printItems = [
		{ value: "", label: "Not printed" },
		{ value: "from", label: "With my details" },
		{ value: "footer", label: "In the footer" },
	];
	const resetItems = [
		{ value: "yearly", label: "Start again at 1 every January" },
		{ value: "never", label: "Keep counting" },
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
		{#if slug && isDefault}
			<span class="rounded-full border border-border px-2 py-0.5 text-xs text-muted-foreground">
				Default
			</span>
		{:else if slug}
			<Button variant="tertiary" onclick={makeDefault}>Make default</Button>
		{/if}
	</div>

	{#if gone}
		<div
			role="alert"
			class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
		>
			<p class="min-w-0 flex-1">This company's file was deleted or moved outside the app.</p>
			<Button variant="secondary" onclick={onback}>Close</Button>
			<Button onclick={() => save(true)}>Save to put it back</Button>
		</div>
	{:else if changed}
		<div
			role="alert"
			class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
		>
			<p class="min-w-0 flex-1">This company changed outside the app. Your edits aren't saved.</p>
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
		<section aria-labelledby="c-details" class="flex flex-col gap-4">
			{@render sectionHead("c-details", "Details")}
			<div class="grid gap-4 sm:grid-cols-2">
				<Input
					label="Name"
					autofocus
					bind:value={draft.name}
					error={nameError}
					description="As it appears on invoices, e.g. the legal name."
				/>
				<Input
					label="Display name"
					bind:value={draft.display_name}
					description="Optional, a shorter name for the app and emails."
				/>
				<Combobox
					label="Country"
					items={countries}
					bind:value={draft.country}
					placeholder="Choose a country"
				/>
				<Input label="Email" type="email" bind:value={draft.email} />
				<Textarea
					label="Address"
					bind:value={draft.address}
					description="One line per row, printed as you type it."
				/>
				<Combobox
					label="Default currency"
					items={currencies}
					bind:value={draft.default_currency}
					placeholder="Choose a currency"
				/>
			</div>
		</section>

		<section aria-labelledby="c-ids" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-ids",
				"IDs",
				"Registration, tax and VAT numbers, printed in this order. Any label works.",
			)}
			<IdList bind:ids={draft.ids} country={draft.country} />
		</section>

		<section aria-labelledby="c-images" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-images",
				"Logo and signature",
				"PNG, JPG or SVG. The image is copied into the vault; a replaced one goes to the vault's trash.",
			)}
			<div class="grid gap-4 sm:grid-cols-2">
				{#each [{ kind: "logo", label: "Logo" }, { kind: "signature", label: "Signature" }] as const as img (img.kind)}
					<div class="flex flex-col gap-2">
						<span class="text-sm font-medium">{img.label}</span>
						<div
							class="flex h-24 items-center justify-center rounded-md border border-dashed border-border p-2"
						>
							{#if previews[img.kind]}
								<img src={previews[img.kind]} alt={img.label} class="max-h-full max-w-full" />
							{:else}
								<span class="text-sm text-muted-foreground">No {img.kind}</span>
							{/if}
						</div>
						<div class="flex gap-2">
							<Button variant="secondary" onclick={() => chooseImage(img.kind)}>
								Choose {img.kind}
							</Button>
							{#if previews[img.kind] || (draft.base[img.kind] && images[img.kind].action === "keep")}
								<Button variant="danger" onclick={() => removeImage(img.kind)}>
									Remove {img.kind}
								</Button>
							{/if}
						</div>
					</div>
				{/each}
			</div>
			<Textarea
				label="Signature text"
				bind:value={draft.signature_text}
				description="Printed under or instead of the signature image, e.g. your name and role."
			/>
		</section>

		<section aria-labelledby="c-accounts" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-accounts",
				"Bank accounts",
				"New invoices use the first account listed for their currency. Move an account up to make it the one used.",
			)}
			{#each draft.payment_accounts as account, i (account)}
				{@const used = usedFor(draft.payment_accounts, i)}
				<div
					class="flex flex-col gap-3 rounded-xl border border-border p-4"
					role="group"
					aria-label="Account {i + 1}"
				>
					<div class="flex items-center gap-2">
						<span class="flex-1 text-sm font-medium">
							Account {i + 1}{account.currencies.length
								? ` · ${account.currencies.join(", ")}`
								: ""}
						</span>
						<Button
							icon
							variant="tertiary"
							aria-label="Move account {i + 1} up"
							disabled={i === 0}
							onclick={() => move(draft.payment_accounts, i, i - 1)}
						>
							<ArrowUp />
						</Button>
						<Button
							icon
							variant="tertiary"
							aria-label="Move account {i + 1} down"
							disabled={i === draft.payment_accounts.length - 1}
							onclick={() => move(draft.payment_accounts, i, i + 1)}
						>
							<ArrowDown />
						</Button>
						<Button
							icon
							variant="danger"
							aria-label="Remove account {i + 1}"
							onclick={() => draft.payment_accounts.splice(i, 1)}
						>
							<X />
						</Button>
					</div>
					<div class="flex flex-wrap items-center gap-2">
						{#each account.currencies as code, c (c)}
							<span
								class="flex items-center gap-1 rounded-full border border-border py-0.5 pr-1 pl-2.5 text-xs"
							>
								{code}
								<button
									type="button"
									class="rounded-full p-0.5 hover:bg-muted"
									aria-label="Remove {code} from account {i + 1}"
									onclick={() => account.currencies.splice(c, 1)}
								>
									<X class="size-3" />
								</button>
							</span>
						{/each}
						{#key account.currencies.length}
							<Combobox
								class="w-48"
								aria-label="Add a currency to account {i + 1}"
								items={currencies.filter((x) => !account.currencies.includes(x.value))}
								placeholder="Add currency"
								onchange={(v) => account.currencies.push(v)}
							/>
						{/key}
					</div>
					{#if account.currencies.length}
						<p class="text-xs text-muted-foreground">
							{used.length
								? `Used for new ${used.join(", ")} invoices.`
								: "An account above is used for these currencies."}
						</p>
					{/if}
					{#each account.fields as field, f (field)}
						<div class="flex items-end gap-2">
							<div class="w-48">
								<Input
									aria-label="Field name {f + 1} of account {i + 1}"
									bind:value={field.label}
									placeholder="Name"
								/>
							</div>
							<div class="flex-1">
								<Input
									aria-label="{field.label || 'Value'} of account {i + 1}"
									bind:value={field.value}
								/>
							</div>
							<Button
								icon
								variant="danger"
								aria-label="Remove field {f + 1} of account {i + 1}"
								onclick={() => account.fields.splice(f, 1)}
							>
								<X />
							</Button>
						</div>
					{/each}
					<div>
						<Button
							variant="tertiary"
							onclick={() => account.fields.push({ label: "", value: "" })}
						>
							<Plus /> Add field
						</Button>
					</div>
				</div>
			{/each}
			<div class="flex flex-wrap items-center gap-2">
				<span class="text-sm text-muted-foreground">Add an account:</span>
				{#each ACCOUNT_PRESETS as preset (preset.value)}
					<Button variant="secondary" onclick={() => addAccount(preset)}>
						{preset.label}
					</Button>
				{/each}
			</div>
		</section>

		<section aria-labelledby="c-numbers" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-numbers",
				"Invoice numbers",
				"How invoices from this company are numbered. The next number is shown once invoices arrive.",
			)}
			<div class="grid gap-4 sm:grid-cols-2">
				<Input
					label="Prefix"
					bind:value={draft.prefix}
					description={draft.format === "client"
						? "Each client gets its own prefix instead: Clients → the client → Their own invoice numbers."
						: "Short letters, e.g. your initials."}
				/>
				<Select
					label="Format"
					items={formats.map((f) => ({ value: f.value, label: f.label }))}
					bind:value={draft.format}
					placeholder="Choose a format"
				/>
				{#if draft.format === "custom"}
					<Input
						label="Pattern"
						bind:value={draft.pattern}
						description={"Placeholders: {{identity.prefix}}, {{seq}}, {{year}}."}
					/>
				{/if}
				{#if draft.format !== "client"}
					<Select
						label="Counting"
						items={resetItems}
						bind:value={draft.reset}
						placeholder="Choose"
					/>
				{/if}
			</div>
		</section>

		<section aria-labelledby="c-tax" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-tax",
				"Tax",
				"Which tax code this company's invoices get, and a VAT registration threshold to watch.",
			)}
			<div class="grid gap-4 sm:grid-cols-2">
				<Select
					label={homeLabel}
					items={taxItems}
					value={draft.tax}
					onchange={(v) => (draft.tax = v)}
				/>
				<Select
					label="Clients abroad"
					items={abroadItems}
					value={draft.taxAbroad}
					onchange={(v) => (draft.taxAbroad = v)}
					disabled={!draft.country}
					description={draft.country ? undefined : "Set the company's country first."}
				/>
			</div>
			<p class="-mt-2 text-sm text-muted-foreground">
				Every invoice gets the code for where its client is. A client, a service or a single invoice
				can still have its own.
			</p>
			{#if taxCodes.length === 0 && taxPresetCodes.length}
				<div class="flex flex-col gap-2">
					<p class="text-sm text-muted-foreground">
						No tax codes yet. Add the ones that fit{draft.country
							? ` from the presets for ${countryName(draft.country)}`
							: ""}; you can change their wording after. Presets are starting points, not legal
						advice.
					</p>
					<ul class="flex flex-col gap-2" aria-label="Tax code presets">
						{#each taxPresetCodes as code (code.id)}
							<li class="flex items-center gap-3 rounded-xl border border-border p-3">
								<div class="min-w-0 flex-1">
									<p class="clip-end text-sm font-medium">{code.label}</p>
									{#if code.note}
										<p class="clip-end text-xs text-muted-foreground">{code.note}</p>
									{/if}
								</div>
								<Button
									variant="secondary"
									aria-label="Add {code.label}"
									onclick={() => addPreset(code)}
								>
									Add
								</Button>
							</li>
						{/each}
					</ul>
				</div>
			{:else if taxRows.length}
				<ul class="flex flex-col gap-1 text-sm" aria-label="Who gets which code">
					{#each taxRows as row, i (i)}
						<li class="flex gap-2">
							<span class="text-muted-foreground">{rowLabel(row.country)}:</span>
							<span>{codeLabel(row.code)}</span>
						</li>
					{/each}
				</ul>
			{/if}
			<div>
				<ManageButton tab="tax">Manage tax codes</ManageButton>
			</div>
			<Checkbox
				label="Watch a VAT registration threshold"
				checked={draft.watch}
				onchange={watchThreshold}
			/>
			{#if draft.watch}
				<div class="grid gap-4 sm:grid-cols-2">
					<Input
						label="Threshold"
						inputmode="decimal"
						bind:value={draft.thresholdAmount}
						error={amountError}
						description="Invoices whose tax codes count toward it are added up once invoices are in the app."
					/>
					<Combobox
						label="Threshold currency"
						items={currencies}
						bind:value={draft.thresholdCurrency}
						placeholder="Choose a currency"
					/>
					<Select
						label="Counted over"
						items={windowItems}
						value={draft.thresholdWindow}
						onchange={(v) => (draft.thresholdWindow = v)}
					/>
					{#if draft.thresholdWindow === "rolling"}
						<Input
							label="Months"
							inputmode="numeric"
							bind:value={draft.thresholdMonths}
							error={monthsError}
						/>
					{/if}
				</div>
				{#if countryThreshold && countryThreshold.amount != null}
					<div>
						<Button
							variant="secondary"
							onclick={() => {
								const t = countryThreshold!;
								draft.thresholdAmount = moneyInput(t.amount, t.currency);
								draft.thresholdCurrency = t.currency ?? "";
								draft.thresholdWindow = t.window ?? "rolling";
								draft.thresholdMonths = t.months != null ? String(t.months) : "";
							}}
						>
							Use {formatMoney(
								countryThreshold.amount,
								countryThreshold.currency,
							)}{countryThreshold.window === "rolling"
								? `, any ${countryThreshold.months ?? 12} months`
								: ""}
						</Button>
					</div>
				{/if}
			{/if}
		</section>

		<section aria-labelledby="c-custom" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-custom",
				"More fields",
				"Anything else about this company. Each field can be used in emails and file names.",
			)}
			<CustomFieldList bind:fields={draft.custom} owner="identity" places={printItems} />
		</section>

		{#if slug}
			<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
				<Button variant="danger" onclick={() => (confirmDelete = true)}>Delete company</Button>
			</section>
		{/if}
	{/if}
</div>

<Dialog
	bind:open={conflict}
	title="This company changed elsewhere"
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
	description="Its folder, with the logo and signature, moves to the vault's trash."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={inUse !== null}
	title="{title} is still in use"
	description="Nothing was deleted. Move these to another company first."
	onclose={() => (inUse = null)}
>
	{#if inUse}
		<ul class="list-disc pl-5 text-sm">
			{#each inUse.clients as client (client)}<li>Client: {client}</li>{/each}
			{#if inUse.invoices}
				<li>{inUse.invoices} {inUse.invoices === 1 ? "invoice" : "invoices"}</li>
			{/if}
		</ul>
	{/if}
</Dialog>
