<!--
  CompanyForm: one company, all of it on one scrolling page (Details · IDs · Logo and signature ·
  Bank accounts · Invoice numbers · More fields). Nothing is written until Save (top bar or ⌘S).
  Save checks the file hasn't changed since it was opened; if it has, asks Reload or Overwrite.
  `slug: null` adds a company; its folder is created by the first Save.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { ArrowDown, ArrowUp, Plus, Trash2, X } from "@lucide/svelte";
	import {
		commands,
		errorText,
		pickImage,
		touches,
		type CompanyFile,
		type DeleteResult,
		type ImageChange,
		type VatSwitch,
	} from "$lib/api";
	import { Button, Chip, Combobox, Dialog, Input, Loading, Select, Switch, Textarea } from "$lib/ui";
	import { usePlaceholders } from "../placeholders.svelte";
	import { formatMoney, parseMoney } from "$lib/money";
	import { countryItems, countryName, currencyItems } from "$lib/data/countries";
	import ManageButton from "../ManageButton.svelte";
	import type { TaxCode, TaxFile } from "../tax/draft";
	import CustomFieldList from "../record/CustomFieldList.svelte";

	const placeholders = usePlaceholders("number");
	import IdList from "../record/IdList.svelte";
	import {
		ACCOUNT_PRESETS,
		fromDraft,
		numberFormats,
		paperItems,
		toDraft,
		usedFor,
		type Draft,
		type Identity,
		type Threshold,
		limitDraft,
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

	/** What the email signature can place, on a line of its own (MAIL-15). */
	const SIGNATURE_IMAGES = [
		{ key: "logo", example: "The logo" },
		{ key: "signature_image", example: "The signature image" },
	];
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
		notesChanged() ||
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
	let countryLimits = $state<Threshold[]>([]);
	/** Per limit, by index: what's wrong with its amount and months. */
	let amountErrors = $state<string[]>([]);
	let monthsErrors = $state<string[]>([]);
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
	async function addPreset(...add: TaxCode[]) {
		if (!taxFile) return;
		error = "";
		try {
			const codes = [...(taxFile.file.codes ?? []), ...add];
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
				countryLimits = country ? ((p.thresholds ?? []) as Threshold[]) : [];
				taxPresetCodes = p.codes.map((c) => c.code as TaxCode);
				vatSwitch = country ? (p.vat_switch ?? null) : null;
			})
			.catch(() => {
				countryLimits = [];
				taxPresetCodes = [];
				vatSwitch = null;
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
	// "In the VAT system" (TAX-20, decision 2026-12-17-1249): a shortcut that sets the two codes
	// above from the country's presets. It's on when clients at home get a standard-rate code.
	let vatSwitch = $state<VatSwitch | null>(null);
	const codeById = (id: string | null | undefined) =>
		id ? taxFile?.file.codes?.find((c) => c.id === id) : undefined;
	const homeRow = $derived(
		taxRows.find((r) => r.country === draft.country) ?? taxRows.find((r) => r.country === null),
	);
	const abroadRow = $derived(
		taxRows.find((r) => r.country === null) ?? homeRow,
	);
	const vatOn = $derived(codeById(homeRow?.code)?.category === "S");
	async function setVat(on: boolean) {
		const sw = vatSwitch;
		if (!sw) return;
		const ids = on ? [sw.home, sw.abroad] : [sw.off];
		const missing = ids
			.filter((id) => !codeById(id))
			.map((id) => taxPresetCodes.find((c) => c.id === id))
			.filter((c): c is TaxCode => !!c);
		if (missing.length) await addPreset(...missing);
		draft.tax = on ? sw.home : sw.off;
		draft.taxAbroad = on ? sw.abroad : "";
	}
	// The note that says why there's no VAT (TAX-21): the code every client gets when off, the one
	// clients abroad get when on. Edited here, written to tax.toml with the company's Save.
	const noteCode = $derived(codeById(vatOn ? abroadRow?.code : homeRow?.code));
	let notes = $state<Record<string, string>>({});
	const noteText = $derived(noteCode ? (notes[noteCode.id] ?? noteCode.note ?? "") : "");
	function notesChanged() {
		return Object.entries(notes).some(([id, text]) => text !== (codeById(id)?.note ?? ""));
	}
	/** Writes edited notes into tax.toml; false (with the error shown) when it couldn't. */
	async function saveNotes(): Promise<boolean> {
		if (!notesChanged()) return true;
		try {
			const state = await commands.loadTax();
			const file = state.file as TaxFile;
			const codes = (file.codes ?? []).map((c) => {
				if (!(c.id in notes)) return c;
				const out = { ...c };
				const text = notes[c.id].replace(/\s+$/, "");
				if (text) out.note = text;
				else delete out.note;
				return out;
			});
			const result = await commands.saveTax({ ...file, codes } as never, state.revision);
			if (result.result === "changed_on_disk") {
				error = "tax.toml changed outside the app. Try again.";
				return false;
			}
			notes = {};
			await loadTax();
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		}
	}

	// VAT limits (F043): what each counts and over which days.
	const WINDOWS = [
		{ value: "rolling", label: "Last months, up to today" },
		{ value: "calendar-year", label: "This calendar year" },
		{ value: "previous-year", label: "Last calendar year" },
	];
	const BASES = [
		{ value: "paid", label: "Payments received" },
		{ value: "supplied", label: "Invoices supplied" },
	];
	/** The known windows, and one typed in the file by hand (kept as it is). */
	const windowItems = (window: string) =>
		WINDOWS.some((w) => w.value === window)
			? WINDOWS
			: [...WINDOWS, { value: window, label: window }];
	function addLimit() {
		draft.limits.push(
			limitDraft({ currency: draft.default_currency || undefined, window: "rolling", months: 12 }),
		);
	}
	function useCountryLimits() {
		draft.limits = countryLimits.map(limitDraft);
	}
	const countryLimitsLabel = $derived(
		`Use the ${countryLimits.length === 1 ? "limit" : "limits"} for ${countryName(draft.country)}`,
	);
	/** "8,000,000.00 RSD, last 12 months, payments received": what the preset button gives. */
	const limitSummary = (t: Threshold) =>
		[
			formatMoney(t.amount ?? 0, t.currency),
			t.window === "rolling"
				? `last ${t.months ?? 12} months`
				: (WINDOWS.find((w) => w.value === t.window)?.label.toLowerCase() ?? t.window),
			(BASES.find((b) => b.value === (t.basis ?? "supplied"))?.label ?? "").toLowerCase(),
		].join(", ");

	onMount(() => {
		if (slug) open(slug);
		loadTax();
	});

	/** Called by the top bar's Save (Companies owns the bar) and by ⌘S. */
	/** Resolves `true` when the company was saved. */
	export async function save(overwrite = false): Promise<boolean> {
		if (saving) return false;
		nameError = draft.name.trim() ? "" : "A company needs a name.";
		// Each limit needs its amount; months, when shown, are a whole number.
		amountErrors = draft.limits.map((l) =>
			parseMoney(l.amount, l.currency) == null ? "Enter an amount, like 8000000." : "",
		);
		monthsErrors = draft.limits.map((l) =>
			l.window === "rolling" && l.months.trim() !== "" && !/^[1-9]\d*$/.test(l.months.trim())
				? "Enter a number of months, like 12."
				: "",
		);
		if (nameError || amountErrors.some(Boolean) || monthsErrors.some(Boolean)) return false;
		saving = true;
		error = "";
		try {
			if (!(await saveNotes())) return false;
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
				label="Email signature"
				bind:value={draft.signature_text}
				placeholders={SIGNATURE_IMAGES}
				description="Under the message in every email: your name, role, links. Markdown, one line each. Type / to put the logo or the signature image on a line; otherwise the logo is at the top and the image under this text."
			/>
		</section>

		<section aria-labelledby="c-pdf" class="flex flex-col gap-4">
			{@render sectionHead(
				"c-pdf",
				"PDF",
				"How this company's invoice PDFs are printed. A sent invoice keeps the paper it was sent on.",
			)}
			<div class="grid gap-4 sm:grid-cols-2">
				<Select
					label="Paper size"
					items={paperItems(draft.paper)}
					bind:value={draft.paper}
					description="US Letter for clients in the US and Canada, A4 almost everywhere else."
				/>
			</div>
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
							<Chip
								removeLabel="Remove {code} from account {i + 1}"
								onremove={() => account.currencies.splice(c, 1)}
							>
								{code}
							</Chip>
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
						placeholders={placeholders.items}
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
				"Which tax code this company's invoices get, and the VAT registration limits to watch.",
			)}
			{#if vatSwitch}
				<Switch
					label="In the VAT system"
					description={vatOn
						? `Clients in ${countryName(draft.country)} get VAT; clients abroad get none, with the note below.`
						: "No VAT on any invoice. The note below is printed on each; leave it empty to print nothing."}
					checked={vatOn}
					onchange={setVat}
				/>
				{#if noteCode}
					<Textarea
						label={vatOn ? "Note for clients abroad" : "Note on invoices"}
						value={noteText}
						oninput={(e: Event) =>
							(notes[noteCode.id] = (e.currentTarget as HTMLTextAreaElement).value)}
						description={vatOn
							? `Optional: why no VAT is charged abroad, as your accountant words it. Saved in the tax code ${noteCode.label}, which every company using it shares.`
							: `Optional. Saved in the tax code ${noteCode.label}, which every company using it shares.`}
					/>
				{/if}
			{/if}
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
			<h3 class="text-sm font-medium">VAT limits</h3>
			{#if !draft.limits.length}
				<p class="text-sm text-muted-foreground">
					No VAT limit watched: Overview shows no VAT threshold for this company. Add one if it has
					to register for VAT once it earns enough.
				</p>
			{/if}
			{#each draft.limits as limit, i (limit)}
				<div
					role="group"
					aria-label="VAT limit {i + 1}"
					class="flex flex-col gap-4 rounded-field border border-border p-4"
				>
					<div class="grid gap-4 sm:grid-cols-2">
						<Input label="Name" bind:value={limit.label} placeholder="Optional" />
						<Input
							label="Amount"
							inputmode="decimal"
							bind:value={limit.amount}
							error={amountErrors[i] ?? ""}
						/>
						<Combobox
							label="Currency"
							items={currencies}
							bind:value={limit.currency}
							placeholder="Choose a currency"
						/>
						<Select
							label="What counts"
							items={BASES}
							value={limit.basis}
							onchange={(v) => (limit.basis = v)}
						/>
						<Select
							label="Counted over"
							items={windowItems(limit.window)}
							value={limit.window}
							onchange={(v) => (limit.window = v)}
						/>
						{#if limit.window === "rolling"}
							<Input
								label="Months"
								inputmode="numeric"
								bind:value={limit.months}
								error={monthsErrors[i] ?? ""}
							/>
						{/if}
					</div>
					<div>
						<Button
							variant="danger"
							onclick={() => {
								draft.limits.splice(i, 1);
								amountErrors = [];
								monthsErrors = [];
							}}
						>
							<Trash2 />Remove this limit
						</Button>
					</div>
				</div>
			{/each}
			<p class="text-sm text-muted-foreground">
				Each limit adds up, in its currency, what its tax codes count. "Payments received" counts
				the money that came in, by its date; for a payment in another currency, what arrived.
			</p>
			<div class="flex flex-wrap gap-2">
				<Button variant="secondary" onclick={addLimit}><Plus />Add a VAT limit</Button>
				{#if countryLimits.length}
					<Button
						variant="secondary"
						title={countryLimits.map(limitSummary).join("; ")}
						onclick={useCountryLimits}
					>
						{countryLimitsLabel}
					</Button>
				{/if}
			</div>
			{#if countryLimits.length}
				<p class="text-sm text-muted-foreground">
					{countryName(draft.country)}: {countryLimits.map(limitSummary).join("; ")}. A starting
					point: check it with your accountant.
				</p>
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
