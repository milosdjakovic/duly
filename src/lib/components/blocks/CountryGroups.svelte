<!--
  CountryGroups: Settings → Country groups. Named lists of countries in vault.toml that block rules
  use ("clients in eu"). Add one (or the EU preset), change its countries, delete it unless a
  block's rules name it. Saving checks vault.toml hasn't changed since it was read.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { ArrowLeft, Plus } from "@lucide/svelte";
	import { commands, errorText, onVaultChanged, touches } from "$lib/api";
	import { Button, Dialog, Input, Loading, TagInput } from "$lib/ui";
	import { useShell } from "../shell.svelte";

	type Preset = { name: string; label: string; countries: string[] };

	let groups = $state<Record<string, string[]>>({});
	let revision = $state("");
	let loaded = $state(false);
	let error = $state("");
	let presets = $state<Preset[]>([]);
	let editing = $state<{
		old: string | null;
		name: string;
		countries: string[];
		pending: string;
		snapshot: string;
	} | null>(null);
	let nameError = $state("");
	let saving = $state(false);
	let inUse = $state<string[] | null>(null);
	let confirmDelete = $state(false);
	let answer = $state<((leave: boolean) => void) | null>(null);

	const names = $derived(Object.keys(groups).sort());
	const fresh = $derived(presets.filter((p) => !(p.name in groups)));
	const snap = (e: NonNullable<typeof editing>) =>
		JSON.stringify([e.name.trim(), e.countries, e.pending.trim()]);
	const dirty = $derived(editing !== null && snap(editing) !== editing.snapshot);

	async function refresh() {
		try {
			const s = await commands.loadCountryGroups();
			groups = s.groups as Record<string, string[]>;
			revision = s.revision;
			error = "";
		} catch (e) {
			error = errorText(e);
		} finally {
			loaded = true;
		}
	}

	onMount(() => {
		refresh();
		commands.countryGroupPresets().then((p) => (presets = p));
		return onVaultChanged((paths) => {
			if (touches(paths, "vault.toml") && !editing) refresh();
		});
	});

	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	function edit(old: string | null, name: string, countries: string[], changed = false) {
		const e = { old, name, countries: [...countries], pending: "", snapshot: "" };
		e.snapshot = changed ? "" : snap(e);
		editing = e;
		nameError = "";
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
		resolve?.(await save());
	}
	async function back() {
		if (await mayLeave()) editing = null;
	}

	/** Runs a change against the revision read; on a change outside the app, reads and retries once. */
	async function change(run: (base: string) => ReturnType<typeof commands.saveCountryGroup>) {
		let result = await run(revision);
		if (result.result === "changed_on_disk") {
			await refresh();
			result = await run(revision);
		}
		return result;
	}

	async function save(): Promise<boolean> {
		if (!editing || saving) return false;
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		const e = editing;
		const name = e.name.trim();
		nameError = !name
			? "A group needs a name."
			: e.old === null && name in groups
				? `There is already a group named ${name}.`
				: "";
		if (nameError) return false;
		saving = true;
		error = "";
		try {
			const countries = [...e.countries, ...(e.pending.trim() ? [e.pending] : [])];
			let result = await commands.saveCountryGroup(name, countries, revision);
			if (result.result === "changed_on_disk") {
				// Saving adds or replaces: a new group mustn't replace one written meanwhile.
				await refresh();
				if (e.old === null && name in groups) {
					nameError = `There is already a group named ${name}.`;
					return false;
				}
				result = await commands.saveCountryGroup(name, countries, revision);
			}
			if (result.result === "changed_on_disk") {
				error = "vault.toml keeps changing outside the app. Try again in a moment.";
				return false;
			}
			editing = null;
			await refresh();
			return true;
		} catch (err) {
			// Rust says what's wrong with the name or a country code.
			const text = errorText(err);
			if (/name/i.test(text)) nameError = text;
			else error = text;
			return false;
		} finally {
			saving = false;
		}
	}

	async function remove() {
		confirmDelete = false;
		const name = editing?.old;
		if (!name) return;
		try {
			const result = await change((base) => commands.deleteCountryGroup(name, base));
			if (result.result === "in_use") inUse = result.paths;
			else if (result.result === "changed_on_disk")
				error = "vault.toml keeps changing outside the app. Try again in a moment.";
			else {
				editing = null;
				await refresh();
			}
		} catch (err) {
			error = errorText(err);
		}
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

<section aria-label="Country groups" class="flex flex-col gap-4">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}

	{#if editing}
		<div class="flex items-center gap-3">
			<Button icon variant="tertiary" aria-label="Back to country groups" onclick={back}>
				<ArrowLeft />
			</Button>
			<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">
				{editing.old ?? (editing.name.trim() || "New country group")}
			</h2>
		</div>
		<div class="grid gap-4 sm:grid-cols-2">
			{#if editing.old === null}
				<Input
					label="Name"
					autofocus
					bind:value={editing.name}
					error={nameError}
					placeholder="west-balkans"
					description="Lowercase letters, digits and dashes. Block rules use it; it can't change later."
				/>
			{/if}
			<div class="sm:col-span-2">
				<TagInput
					label="Countries"
					autofocus={editing.old !== null}
					bind:values={editing.countries}
					bind:pending={editing.pending}
					placeholder="DE"
					description="Two-letter country codes, e.g. DE, FR, RS."
				/>
			</div>
		</div>
		{#if editing.old !== null}
			<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
				<Button variant="danger" onclick={() => (confirmDelete = true)}>Delete group</Button>
			</section>
		{/if}
	{:else}
		<div class="flex items-start justify-between gap-3">
			<p class="max-w-prose text-sm text-muted-foreground">
				Named lists of countries, so a block can be for "clients in the EU" without listing them
				every time.
			</p>
			<Button variant="secondary" onclick={() => edit(null, "", [])}><Plus />Add group</Button>
		</div>
		{#if !loaded}
			<Loading />
		{:else}
			{#if names.length}
				<ul class="flex flex-col gap-2" aria-label="Country groups">
					{#each names as name (name)}
						<li>
							<button
								type="button"
								class="flex w-full flex-col gap-1 rounded-xl border border-border p-3 text-left outline-none hover:bg-hover focus-visible:ring-3 focus-visible:ring-ring/50"
								aria-label="Open {name}"
								onclick={() => edit(name, name, groups[name])}
							>
								<span class="font-medium">{name}</span>
								<span class="text-sm text-muted-foreground">
									{groups[name].length
										? `${groups[name].length} ${groups[name].length === 1 ? "country" : "countries"}: ${groups[name].join(", ")}`
										: "No countries yet"}
								</span>
							</button>
						</li>
					{/each}
				</ul>
			{:else}
				<p class="text-sm">No country groups yet.</p>
			{/if}
			{#each fresh as preset (preset.name)}
				<div class="flex items-start gap-3 rounded-xl border border-dashed border-border p-3">
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<span class="font-medium">{preset.label}</span>
						<span class="text-sm text-muted-foreground">
							"{preset.name}", {preset.countries.length} countries. Check the list is still current.
						</span>
					</div>
					<Button
						variant="secondary"
						aria-label="Add {preset.label}"
						onclick={() => edit(null, preset.name, preset.countries, true)}
					>
						Add
					</Button>
				</div>
			{/each}
		{/if}
	{/if}
</section>

<Dialog
	bind:open={confirmDelete}
	title="Delete the group {editing?.old}?"
	description="Its countries are only a list here; no client or invoice changes."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={inUse !== null}
	title="This group is still in use"
	description="Nothing was deleted. These blocks' rules name it, so it stays."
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
	title="Save changes to this group?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
