<!--
  LanguageSettings: Settings → Languages (#17). The vault's defaults (language, date format, number
  format in vault.toml), then the languages a PDF has words for. Opening one edits its words in
  templates/pdf/labels/<code>.toml: a blank word keeps the built-in one, shown as the placeholder.
  Rust checks codes and formats and writes the files (docs/product/behaviour/languages.md).
-->
<script lang="ts">
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { onMount } from "svelte";
	import { ArrowLeft, Pencil, Plus } from "@lucide/svelte";
	import {
		commands,
		errorText,
		onVaultChanged,
		touches,
		type FormatExample,
		type LabelWord,
		type Language,
	} from "$lib/api";
	import { languageName } from "$lib/data/countries";
	import { Button, Dialog, Input, Loading, Select } from "$lib/ui";
	import { useShell } from "../shell.svelte";

	type Defaults = { language: string; dateFormat: string; numberFormat: string };
	type Editing = {
		code: string;
		builtIn: boolean;
		file: boolean;
		words: LabelWord[];
		values: Record<string, string>;
		revision: string;
		snapshot: string;
	};

	const GROUPS = [
		{ id: "invoice", label: "Invoice, quote and credit note" },
		{ id: "statement", label: "Statement" },
	];

	let defaults = $state<Defaults>({ language: "", dateFormat: "", numberFormat: "" });
	let defaultsSnapshot = $state("");
	let defaultsRevision = $state("");
	let example = $state<FormatExample | null>(null);
	let exampleAsked = 0;
	let languages = $state<Language[]>([]);
	let loaded = $state(false);
	let error = $state("");
	let saving = $state(false);
	let editing = $state<Editing | null>(null);
	let adding = $state(false);
	let newCode = $state("");
	let codeError = $state("");
	let confirmRemove = $state(false);
	let answer = $state<((leave: boolean) => void) | null>(null);

	const snapDefaults = (d: Defaults) =>
		JSON.stringify([d.language.trim(), d.dateFormat.trim(), d.numberFormat.trim()]);
	const snapWords = (e: Editing) =>
		JSON.stringify(e.words.map((w) => (e.values[w.key] ?? "").trim()));
	const dirty = $derived(
		editing ? snapWords(editing) !== editing.snapshot : snapDefaults(defaults) !== defaultsSnapshot,
	);

	const languageItems = $derived.by(() => {
		const items = languages.map((l) => ({ value: l.code, label: languageName(l.code) }));
		const own = defaults.language.trim();
		if (own && !languages.some((l) => l.code === own.toLowerCase())) {
			items.push({ value: own, label: `${languageName(own)}, words in English` });
		}
		return items;
	});

	function describe(l: Language): string {
		if (l.built_in) return l.file ? `Built in, words changed in ${l.code}.toml` : "Built in";
		return `Words from ${l.code}.toml, English where it leaves one out`;
	}

	async function loadDefaults() {
		const d = await commands.loadLanguageDefaults();
		defaults = {
			language: d.language || "en",
			dateFormat: d.date_format,
			numberFormat: d.number_format,
		};
		defaultsSnapshot = snapDefaults(defaults);
		defaultsRevision = d.revision;
	}

	async function refresh() {
		try {
			await loadDefaults();
			languages = await commands.languages();
			error = "";
		} catch (e) {
			error = errorText(e);
		} finally {
			loaded = true;
		}
	}

	onMount(() => {
		refresh();
		return onVaultChanged(async (paths) => {
			if (touches(paths, "templates/pdf/labels/")) {
				languages = await commands.languages().catch(() => languages);
			}
			if (touches(paths, "vault.toml") && !editing && !dirty) refresh();
		});
	});

	$effect(() => {
		const asked = ++exampleAsked;
		const { language, dateFormat, numberFormat } = defaults;
		commands
			.defaultsExample(language, dateFormat, numberFormat)
			.then((e) => asked === exampleAsked && (example = e))
			.catch(() => asked === exampleAsked && (example = null));
	});

	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	/** Opens a language's words; Rust says what is wrong with a code. */
	async function open(code: string): Promise<string> {
		try {
			const w = await commands.loadLanguageWords(code);
			const values: Record<string, string> = {};
			for (const word of w.words) values[word.key] = word.value ?? "";
			const e: Editing = {
				code: w.code,
				builtIn: w.built_in,
				file: w.file,
				words: w.words,
				values,
				revision: w.revision,
				snapshot: "",
			};
			e.snapshot = snapWords(e);
			editing = e;
			error = "";
			return "";
		} catch (err) {
			return errorText(err);
		}
	}

	async function edit(code: string) {
		if (!(await mayLeave())) return;
		const problem = await open(code);
		if (problem) error = problem;
	}

	async function add() {
		const code = newCode.trim();
		if (!code) {
			codeError = "Type the language's code, like de or fr.";
			return;
		}
		codeError = await open(code);
		if (!codeError) {
			adding = false;
			newCode = "";
		}
	}

	function mayLeave(): Promise<boolean> {
		if (!dirty) return Promise.resolve(true);
		answer?.(false);
		return new Promise((resolve) => (answer = resolve));
	}
	function reply(leave: boolean) {
		answer?.(leave);
		answer = null;
		if (leave) discard();
	}
	function discard() {
		if (editing) editing = null;
		else refresh();
	}
	async function saveAndLeave() {
		const resolve = answer;
		answer = null;
		resolve?.(await save());
	}
	async function back() {
		if (await mayLeave()) editing = null;
	}

	const CHANGED = "changed outside the app since you opened it. Nothing was saved: go back and open it again.";

	async function save(): Promise<boolean> {
		if (saving || !dirty) return !dirty;
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		saving = true;
		error = "";
		try {
			if (editing) {
				const e = editing;
				const words: Record<string, string> = {};
				for (const w of e.words) words[w.key] = e.values[w.key] ?? "";
				const result = await commands.saveLanguageWords(e.code, words, e.revision);
				if (result.result === "changed_on_disk") {
					error = `${e.code}.toml ${CHANGED}`;
					return false;
				}
				editing = null;
				languages = await commands.languages();
				return true;
			}
			const { language, dateFormat, numberFormat } = defaults;
			const run = (base: string) =>
				commands.saveLanguageDefaults(language, dateFormat, numberFormat, base);
			let result = await run(defaultsRevision);
			if (result.result === "changed_on_disk") {
				// Only these three keys change, so a newer vault.toml is safe to save into.
				defaultsRevision = (await commands.loadLanguageDefaults()).revision;
				result = await run(defaultsRevision);
			}
			if (result.result === "changed_on_disk") {
				error = "vault.toml keeps changing outside the app. Try again in a moment.";
				return false;
			}
			await loadDefaults();
			return true;
		} catch (err) {
			error = errorText(err);
			return false;
		} finally {
			saving = false;
		}
	}

	async function remove() {
		confirmRemove = false;
		const e = editing;
		if (!e) return;
		try {
			const result = await commands.deleteLanguageWords(e.code, e.revision);
			if (result.result === "changed_on_disk") {
				error = `${e.code}.toml ${CHANGED}`;
				return;
			}
			editing = null;
			languages = await commands.languages();
		} catch (err) {
			error = errorText(err);
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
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
		shell.actions = dirty ? formBar : null;
		return () => {
			shell.actions = null;
		};
	});
	$effect(() => {
		if (!shell) return;
		shell.primary =
			editing || dirty
				? { label: "Save", onclick: () => save(), disabled: !dirty || saving, title: "Save (⌘S)" }
				: null;
		return () => {
			if (shell) shell.primary = null;
		};
	});
</script>

<svelte:window {onkeydown} />

{#snippet formBar()}
	<span class="size-2 rounded-full bg-foreground/60" role="status" aria-label="Unsaved changes"
	></span>
{/snippet}

<section aria-label="Languages" class="flex flex-col gap-6">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}

	{#if editing}
		<div class="flex items-center gap-3">
			<Button icon variant="tertiary" aria-label="Back to languages" onclick={back}>
				<ArrowLeft />
			</Button>
			<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">
				{languageName(editing.code)} words
			</h2>
		</div>
		<p class="max-w-prose text-sm text-muted-foreground">
			A blank word prints {editing.builtIn ? "the built-in one" : "in English"}, shown in grey. Saved
			to templates/pdf/labels/{editing.code}.toml.
		</p>
		{#each GROUPS as group, g (group.id)}
			<section aria-label={group.label} class="flex flex-col gap-3">
				<h3 class="font-semibold">{group.label}</h3>
				<div class="grid gap-4 sm:grid-cols-2">
					{#each editing.words.filter((w) => w.group === group.id) as word, i (word.key)}
						<Input
							label={word.label}
							autofocus={g === 0 && i === 0}
							bind:value={editing.values[word.key]}
							placeholder={word.standard}
							description={word.capitals ? "Prints in capitals." : undefined}
						/>
					{/each}
				</div>
			</section>
		{/each}
		{#if editing.file}
			<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
				<Button variant="danger" onclick={() => (confirmRemove = true)}>
					{editing.builtIn ? "Use built-in words" : "Delete language"}
				</Button>
			</section>
		{/if}
	{:else if !loaded}
		<Loading />
	{:else}
		<section aria-label="Defaults" class="flex flex-col gap-3">
			<h3 class="font-semibold">Defaults</h3>
			<p class="max-w-prose text-sm text-muted-foreground">
				What every client receives, unless the client sets their own.
			</p>
			<div class="grid gap-4 sm:grid-cols-3">
				<Select
					label="Language"
					items={languageItems}
					value={defaults.language}
					onchange={(v) => (defaults.language = v)}
				/>
				<Input
					label="Date format"
					bind:value={defaults.dateFormat}
					placeholder="YYYY-MM-DD"
					description={example ? `Prints ${example.date}.` : undefined}
				/>
				<Input
					label="Number format"
					bind:value={defaults.numberFormat}
					placeholder="1,234.56"
					error={example?.problem ?? ""}
					description={example
						? `Prints ${example.amount}. Empty: the language's.`
						: "Empty: the language's."}
				/>
			</div>
		</section>

		<section aria-label="Words" class="flex flex-col gap-3">
			<div class="flex items-start justify-between gap-3">
				<div class="flex flex-col gap-1">
					<h3 class="font-semibold">Words</h3>
					<p class="max-w-prose text-sm text-muted-foreground">
						What a PDF prints in each language. Change any word, or add a language.
					</p>
				</div>
				<Button variant="secondary" onclick={() => (adding = true)}><Plus />Add language</Button>
			</div>
			<RecordRows label="Languages" columns="minmax(0,1fr)">
				{#each languages as l (l.code)}
					<RecordRow
						name={languageName(l.code)}
						main={{ label: "Edit words", icon: Pencil, onclick: () => edit(l.code) }}
					>
						<span class="flex min-w-0 flex-col gap-1">
							<span class="font-medium">{languageName(l.code)}</span>
							<span class="text-sm text-muted-foreground">{l.code} · {describe(l)}</span>
						</span>
					</RecordRow>
				{/each}
			</RecordRows>
		</section>
	{/if}
</section>

<Dialog
	bind:open={adding}
	title="Add a language"
	description="Its words start in English, for you to change."
>
	<Input
		label="Language code"
		autofocus
		bind:value={newCode}
		error={codeError}
		placeholder="de"
		description={newCode.trim() && !codeError
			? languageName(newCode.trim())
			: "Two or three letters, like de or fr; fr-ch for a region."}
		onkeydown={(e) => e.key === "Enter" && add()}
	/>
	{#snippet footer()}
		<Button onclick={add}>Add</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={confirmRemove}
	title={editing?.builtIn
		? `Use the built-in ${languageName(editing?.code ?? "")} words?`
		: `Delete ${languageName(editing?.code ?? "")}?`}
	description={editing?.builtIn
		? `${editing?.code}.toml goes to the vault's trash, and PDFs print the built-in words again.`
		: `${editing?.code}.toml goes to the vault's trash. Clients with this language get English words.`}
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>
			{editing?.builtIn ? "Use built-in words" : "Delete"}
		</Button>
	{/snippet}
</Dialog>

<Dialog
	open={answer !== null}
	title="Save your changes?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
