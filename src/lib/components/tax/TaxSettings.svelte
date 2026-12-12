<!--
  TaxSettings: Settings → Tax. The tax codes in `tax.toml` (docs/vault-format/tax.md): the list
  with the default, presets for the default company's country, and one code's form. Saving a code
  writes the whole file if it hasn't changed since it was read; otherwise the edit is applied to
  the new version. Leaving a code with unsaved changes asks first.
-->
<script lang="ts">
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { onMount } from "svelte";
	import { ArrowLeft, Pencil, Plus } from "@lucide/svelte";
	import { commands, errorText, onVaultChanged, touches, type TaxState } from "$lib/api";
	import { Button, Checkbox, Dialog, Input, Loading, Select, TagInput, Textarea } from "$lib/ui";
	import { copy } from "../record/fields";
	import { useShell } from "../shell.svelte";
	import {
		blankCode,
		CATEGORIES,
		fromDraft,
		parsePercent,
		percent,
		toDraft,
		type CodeDraft,
		type TaxCode,
		type TaxFile,
	} from "./draft";

	type Preset = { country: string | null; code: TaxCode };
	type Check = { warnings: string[]; unconfirmed: boolean };

	let file = $state<TaxFile>({});
	let revision = $state("none");
	let loaded = $state(false);
	let error = $state("");
	let presets = $state<Preset[]>([]);
	let country = $state<string | null>(null);
	let checks = $state<Record<string, Check>>({});

	// Editing one code: its index in the file, or null for a new one.
	let editing = $state<{ index: number | null; draft: CodeDraft; snapshot: string } | null>(null);
	let saving = $state(false);
	let rateError = $state("");
	let labelError = $state("");
	let check = $state<Check>({ warnings: [], unconfirmed: false });
	let picking = $state(false);
	let inUse = $state<string[] | null>(null);
	let confirmDelete = $state(false);
	/** The code being saved changed outside the app: "Overwrite with mine" writes it into this. */
	let conflict = $state<{ apply: (f: TaxFile) => TaxFile; latest: TaxState } | null>(null);
	let checking = 0;
	let answer = $state<((leave: boolean) => void) | null>(null);

	const codes = $derived(file.codes ?? []);
	const dirty = $derived(
		editing !== null && JSON.stringify(fromDraft(editing.draft)) !== editing.snapshot,
	);
	const fresh = $derived(presets.filter((p) => !codes.some((c) => c.id === p.code.id)));
	const countryName = (c: string) => new Intl.DisplayNames(["en"], { type: "region" }).of(c) ?? c;

	async function refresh() {
		try {
			const state = await commands.loadTax();
			file = state.file as TaxFile;
			revision = state.revision;
			error = "";
			const all: Record<string, Check> = {};
			for (const code of codes) all[code.id] = await commands.checkTaxCode(code as never);
			checks = all;
		} catch (e) {
			error = errorText(e);
		} finally {
			loaded = true;
		}
	}

	async function loadPresets() {
		try {
			const options = await commands.clientOptions();
			const company = options.companies.find((c) => c.slug === options.default_company);
			country = company?.country ?? null;
		} catch {
			country = null;
		}
		presets = (await commands.taxPresets(country)).codes as Preset[];
	}

	onMount(() => {
		refresh();
		loadPresets();
		return onVaultChanged((paths) => {
			if (touches(paths, "tax.toml") && !editing) refresh();
			if (touches(paths, "identities/") || touches(paths, "vault.toml")) loadPresets();
		});
	});

	// Warnings follow the form as it's typed (Rust decides what doesn't fit).
	$effect(() => {
		if (!editing) return;
		const code = fromDraft(editing.draft);
		const asked = ++checking;
		commands.checkTaxCode(code as never).then((c) => {
			if (asked === checking) check = c;
		});
	});

	// Rust holds quit and window close while there are unsaved edits.
	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	function edit(index: number | null, code: TaxCode) {
		const draft = toDraft(code);
		editing = { index, draft, snapshot: JSON.stringify(fromDraft(toDraft(code))) };
		rateError = "";
		labelError = "";
		picking = false;
	}
	/** A preset or a blank code: a new code, not saved until Save. */
	function add(code: TaxCode) {
		edit(null, copy(code));
		if (code.label) editing!.snapshot = ""; // a preset is a change worth saving as it is
	}

	function mayLeave(): Promise<boolean> {
		if (!dirty) return Promise.resolve(true);
		answer?.(false);
		return new Promise((resolve) => (answer = resolve));
	}
	function reply(leave: boolean) {
		answer?.(leave);
		answer = null;
		if (leave) editing = null;
	}
	async function saveAndLeave() {
		const resolve = answer;
		answer = null;
		const ok = await save();
		resolve?.(ok);
	}
	async function back() {
		if (!(await mayLeave())) return;
		editing = null;
		refresh();
	}

	/**
	 * Writes `apply(file)`. On a change on disk it applies `apply` to the new version and tries once
	 * more, unless `own` (the code being saved, as it was opened) changed there too: then it asks.
	 */
	async function write(
		apply: (f: TaxFile) => TaxFile,
		own?: TaxCode,
		base?: { file: TaxFile; revision: string },
	): Promise<boolean> {
		saving = true;
		error = "";
		try {
			let result = await commands.saveTax(
				apply(copy(base?.file ?? file)) as never,
				base?.revision ?? revision,
			);
			if (result.result === "changed_on_disk") {
				const state = await commands.loadTax();
				const now = (state.file.codes ?? []).find((c) => c.id === own?.id);
				if (own && JSON.stringify(now ?? null) !== JSON.stringify(own)) {
					conflict = { apply, latest: state };
					return false;
				}
				result = await commands.saveTax(apply(state.file as TaxFile) as never, state.revision);
			}
			if (result.result === "changed_on_disk") {
				error = "tax.toml keeps changing outside the app. Try again in a moment.";
				return false;
			}
			await refresh();
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			saving = false;
		}
	}

	/** Called by the top bar's Save and ⌘S. */
	async function save(): Promise<boolean> {
		if (!editing || saving) return false;
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		labelError = editing.draft.label.trim() ? "" : "A tax code needs a name.";
		rateError =
			parsePercent(editing.draft.rate) === undefined ? "Enter a rate like 20 or 8.5." : "";
		if (labelError || rateError) return false;
		const code = fromDraft(editing.draft);
		// A new code (even a preset already in the file) is added; an opened one is found by id.
		const id = editing.index === null ? null : editing.draft.base.id;
		const ok = await write(
			(f) => {
				const list = f.codes ?? [];
				const at = id ? list.findIndex((c) => c.id === id) : -1;
				if (at >= 0) list[at] = code;
				else list.push(code);
				return { ...f, codes: list };
			},
			id ? editing.draft.base : undefined,
		);
		if (ok) editing = null;
		return ok;
	}

	async function makeDefault(id: string) {
		await write((f) => ({ ...f, default: id }));
	}

	async function askDelete() {
		const id = editing?.index === null ? null : editing?.draft.base.id;
		if (!id) {
			editing = null;
			return;
		}
		try {
			const uses = await commands.taxCodeUses(id);
			if (uses.length) inUse = uses;
			else confirmDelete = true;
		} catch (e) {
			error = errorText(e);
		}
	}
	/** Rust checks the uses again and deletes in one step. */
	async function remove() {
		confirmDelete = false;
		const id = editing?.draft.base.id;
		if (!id) return;
		try {
			let result = await commands.deleteTaxCode(id, revision);
			if (result.result === "changed_on_disk") {
				await refresh();
				result = await commands.deleteTaxCode(id, revision);
			}
			if (result.result === "in_use") inUse = result.paths;
			else if (result.result === "changed_on_disk")
				error = "tax.toml keeps changing outside the app. Try again in a moment.";
			else {
				editing = null;
				await refresh();
			}
		} catch (e) {
			error = errorText(e);
		}
	}

	/** "Overwrite with mine": this code replaces the version written outside. */
	async function overwrite() {
		const c = conflict;
		conflict = null;
		if (!c) return;
		if (
			await write(c.apply, undefined, {
				file: c.latest.file as TaxFile,
				revision: c.latest.revision,
			})
		)
			editing = null;
	}
	/** "Reload": the outside version, opened again. */
	async function reload() {
		const id = editing?.draft.base.id;
		conflict = null;
		await refresh();
		const index = (file.codes ?? []).findIndex((c) => c.id === id);
		const code = (file.codes ?? [])[index];
		if (code) edit(index, code);
		else editing = null;
	}

	function onkeydown(e: KeyboardEvent) {
		if (editing && e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			save();
		}
	}

	const shell = useShell();
	$effect(() => {
		if (!shell) return;
		shell.guard = mayLeave;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
		};
	});
	$effect(() => {
		if (!shell) return;
		shell.actions = editing ? formBar : null;
		return () => {
			shell.actions = null;
		};
	});
	$effect(() => {
		if (!shell) return;
		shell.primary = editing
			? { label: "Save", onclick: () => save(), disabled: !dirty || saving, title: "Save (⌘S)" }
			: null;
		return () => {
			if (shell) shell.primary = null;
		};
	});
</script>

<svelte:window {onkeydown} />

{#snippet formBar()}
	{#if dirty}
		<span class="size-2 rounded-full bg-foreground/60" role="status" aria-label="Unsaved changes"
		></span>
	{/if}
{/snippet}

{#snippet presetList(list: Preset[])}
	<ul class="flex flex-col gap-2" aria-label="Presets">
		{#each list as preset (preset.code.id)}
			<li class="flex items-start gap-3 rounded-xl border border-border p-3">
				<div class="flex min-w-0 flex-1 flex-col gap-1">
					<span class="font-medium">{preset.code.label}</span>
					<span class="text-sm text-muted-foreground">
						{preset.code.category} · {percent(preset.code.rate_bp)}{preset.country
							? ` · ${countryName(preset.country)}`
							: " · any country"}
					</span>
					{#if preset.code.note}
						<span class="text-sm whitespace-pre-line text-muted-foreground">
							{preset.code.note}
						</span>
					{/if}
				</div>
				<Button
					variant="secondary"
					aria-label="Add {preset.code.label}"
					onclick={() => add(preset.code)}
				>
					Add
				</Button>
			</li>
		{/each}
	</ul>
{/snippet}

<section aria-label="Tax" class="flex flex-col gap-4">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}

	{#if editing}
		{@const d = editing.draft}
		<div class="flex items-center gap-3">
			<Button icon variant="tertiary" aria-label="Back to tax codes" onclick={back}>
				<ArrowLeft />
			</Button>
			<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">
				{d.label.trim() || "New tax code"}
			</h2>
		</div>
		{#if check.warnings.length}
			<ul
				role="status"
				class="flex flex-col gap-1 rounded-md border border-border bg-muted p-3 text-sm"
			>
				{#each check.warnings as w (w)}<li>{w}</li>{/each}
			</ul>
		{/if}
		<div class="grid gap-4 sm:grid-cols-2">
			<Input
				label="Name"
				autofocus
				bind:value={d.label}
				error={labelError}
				description="What you pick on services, clients and lines."
			/>
			<Select label="Category" items={CATEGORIES} bind:value={d.category} />
			<Input
				label="Rate (%)"
				inputmode="decimal"
				bind:value={d.rate}
				placeholder="0"
				error={rateError}
			/>
			<Input
				label="Reason code"
				bind:value={d.exemption}
				description="Optional standard code for e-invoices, e.g. VATEX-EU-AE."
			/>
			<div class="sm:col-span-2">
				<Textarea
					label="Note on the invoice"
					bind:value={d.note}
					description="Printed once on every invoice that uses this code, e.g. why no VAT is charged."
				/>
			</div>
			<Input
				label="Wording confirmed by"
				bind:value={d.source}
				description={check.unconfirmed
					? "Confirm the wording with your accountant, then note who did. Not printed."
					: "Not printed."}
			/>
			<div class="flex flex-col justify-center">
				<Checkbox label="Counts toward the VAT registration threshold" bind:checked={d.counts} />
			</div>
		</div>
		<section aria-labelledby="tax-when" class="flex flex-col gap-4">
			<div class="flex flex-col gap-1">
				<h3 id="tax-when" class="text-base font-semibold">Use automatically</h3>
				<p class="text-sm text-muted-foreground">
					For clients in these countries, when nothing more specific is set. Country codes, e.g. RS
					or DE. Both empty: only when picked.
				</p>
			</div>
			<div class="grid gap-4 sm:grid-cols-2">
				<TagInput label="Client country is" bind:values={d.countries} placeholder="RS" />
				<TagInput label="Client country is not" bind:values={d.notCountries} placeholder="RS" />
			</div>
		</section>
		<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
			<Button variant="danger" onclick={askDelete}>
				{editing.index === null ? "Discard" : "Delete tax code"}
			</Button>
		</section>
	{:else}
		<div class="flex items-start justify-between gap-3">
			<p class="max-w-prose text-sm text-muted-foreground">
				How VAT is handled on your invoices. Each code says the VAT category and rate, and the note
				printed on invoices that use it.
			</p>
			{#if codes.length}
				<Button variant="secondary" onclick={() => (picking = true)}><Plus />Add tax code</Button>
			{/if}
		</div>
		{#if !loaded}
			<Loading />
		{:else if codes.length === 0}
			<p class="text-sm">
				No tax codes yet. Start from a preset{country ? ` for ${countryName(country)}` : ""}, then
				adjust its wording. Presets are starting points, not legal advice.
			</p>
			{@render presetList(presets)}
			<div>
				<Button variant="secondary" onclick={() => add(blankCode())}>Blank tax code</Button>
			</div>
		{:else}
			<Select
				label="Default code"
				items={codes.map((c) => ({ value: c.id, label: c.label || c.id }))}
				value={file.default ?? ""}
				onchange={makeDefault}
			/>
			<RecordRows label="Tax codes" columns="minmax(0,1fr)">
				{#each codes as code, i (i)}
					{@const c = checks[code.id]}
					<RecordRow
						name={code.label || code.id}
						main={{ label: "Edit", icon: Pencil, onclick: () => edit(i, code) }}
					>
						<span class="flex min-w-0 flex-col gap-1">
							<span class="flex items-center gap-2 font-medium">
								{code.label || code.id}
								{#if code.id === file.default}
									<span class="rounded-full border border-border px-2 text-xs font-normal">
										Default
									</span>
								{/if}
							</span>
							<span class="text-sm text-muted-foreground">
								{code.category} · {percent(code.rate_bp)}{code.counts_toward_threshold === false
									? " · not counted toward the VAT threshold"
									: ""}
							</span>
							{#if c?.warnings.length}
								<span class="text-sm text-destructive">{c.warnings[0]}</span>
							{:else if c?.unconfirmed}
								<span class="text-sm text-muted-foreground">
									Confirm the wording with your accountant.
								</span>
							{/if}
						</span>
					</RecordRow>
				{/each}
			</RecordRows>
		{/if}
	{/if}
</section>

<Dialog
	bind:open={picking}
	title="Add a tax code"
	description="Start from a preset or a blank code."
>
	{#if fresh.length}
		{@render presetList(fresh)}
	{:else}
		<p class="text-sm text-muted-foreground">Every preset is already in your codes.</p>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" onclick={() => add(blankCode())}>Blank tax code</Button>
	{/snippet}
</Dialog>

<Dialog
	open={conflict !== null}
	title="tax.toml changed elsewhere"
	description="This code changed since you opened it, maybe on another computer or in a text editor."
	onclose={() => (conflict = null)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={reload}>Reload and lose my changes</Button>
		<Button onclick={overwrite}>Overwrite with mine</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={confirmDelete}
	title="Delete {editing?.draft.label || 'this code'}?"
	description="Invoices that used it keep their own copy."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={inUse !== null}
	title="This code is still in use"
	description="Nothing was deleted. These name it, so it stays."
	onclose={() => (inUse = null)}
>
	{#if inUse}
		<ul class="list-disc pl-5 text-sm">
			{#each inUse as path (path)}<li>{path}</li>{/each}
		</ul>
	{/if}
</Dialog>

<Dialog
	open={answer !== null}
	title="Save changes to this tax code?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
