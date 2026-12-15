<!--
  Companies: the list of the user's companies, and one company's form. Leaving the form (Back, or
  another section) with unsaved changes asks first.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { commands, errorText, onVaultChanged, touches, type CompanyCard } from "$lib/api";
	import { Button, Dialog, Loading } from "$lib/ui";
	import { NEW } from "../history.svelte";
	import { useShell } from "../shell.svelte";
	import { lastList } from "../lists";
	import CompanyForm from "./CompanyForm.svelte";
	import CompanyList from "./CompanyList.svelte";

	let { year = new Date().getFullYear() }: { year?: number } = $props();

	type View = { kind: "list" } | { kind: "edit"; slug: string | null; key: number };
	let view = $state<View>({ kind: "list" });
	let cards = $state<CompanyCard[] | null>(lastList.companies);
	let error = $state("");
	let dirty = $state(false);
	let saving = $state(false);
	let form = $state<CompanyForm | null>(null);
	let answer = $state<((leave: boolean) => void) | null>(null);
	let opened = 0;

	async function refresh() {
		try {
			cards = lastList.companies = await commands.listCompanies();
			error = "";
		} catch (e) {
			error = errorText(e);
		}
	}
	onMount(refresh);

	// Outside changes: the list reloads; an open company decides for itself (CompanyForm.outside).
	onMount(() =>
		onVaultChanged((paths) => {
			if (view.kind === "edit") form?.outside(paths);
			else if (touches(paths, "identities/") || touches(paths, "vault.toml")) refresh();
		}),
	);

	// Rust holds quit and window close while there are unsaved edits, and asks the shell.
	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	/** Resolves `true` when there's nothing unsaved, or the user saved or chose not to. */
	function mayLeave(): Promise<boolean> {
		if (view.kind !== "edit" || !dirty) return Promise.resolve(true);
		answer?.(false); // asked again while asking: the earlier request stays put
		return new Promise((resolve) => (answer = resolve));
	}
	function reply(leave: boolean) {
		answer?.(leave);
		answer = null;
		if (leave) dirty = false;
	}
	async function saveAndLeave() {
		const resolve = answer;
		answer = null;
		const saved = (await form?.save()) ?? false;
		// Not saved (a missing name, a conflict): stay, the form shows why.
		resolve?.(saved);
		if (saved) dirty = false;
	}

	function edit(slug: string | null) {
		dirty = false;
		view = { kind: "edit", slug, key: ++opened };
	}
	async function backToList() {
		if (!(await mayLeave())) return;
		dirty = false;
		view = { kind: "list" };
		refresh();
	}

	async function makeDefault(slug: string) {
		try {
			await commands.makeDefaultCompany(slug);
			refresh();
		} catch (e) {
			error = errorText(e);
		}
	}

	async function reveal(slug: string) {
		try {
			await commands.revealCompany(slug);
		} catch (e) {
			error = errorText(e);
		}
	}

	const shell = useShell();
	// Back and forward: say where this is, and reopen a place they return to.
	onMount(() =>
		shell?.reopens("companies", (record) => {
			dirty = false;
			if (record) edit(record === NEW ? null : record);
			else {
				view = { kind: "list" };
				refresh();
			}
		}),
	);
	$effect(() => {
		if (!shell) return;
		if (view.kind !== "edit") return shell.here("companies", null, "Companies");
		const slug = view.slug;
		if (!slug) return shell.here("companies", NEW, "New company");
		shell.here("companies", slug, cards?.find((c) => c.slug === slug)?.name ?? slug);
	});
	$effect(() => {
		if (!shell) return;
		shell.guard = mayLeave;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
		};
	});
	// The top bar's actions: "New company" on the list, Save on a company.
	$effect(() => {
		if (!shell) return;
		shell.actions = view.kind === "edit" ? formBar : null;
		return () => {
			shell.actions = null;
		};
	});
	$effect(() => {
		if (!shell) return;
		shell.primary =
			view.kind === "edit"
				? {
						label: "Save",
						onclick: () => form?.save(),
						disabled: !dirty || saving,
						title: "Save (⌘S)",
					}
				: cards?.length
					? { label: "New company", onclick: () => edit(null) }
					: null;
		return () => {
			if (shell) shell.primary = null;
		};
	});
</script>

{#snippet formBar()}
	{#if dirty}
		<span class="size-2 rounded-full bg-foreground/60" role="status" aria-label="Unsaved changes"
		></span>
	{/if}
{/snippet}

<div class="flex flex-col gap-content">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}
	{#if view.kind === "edit"}
		{#key view.key}
			<CompanyForm
				bind:this={form}
				slug={view.slug}
				{year}
				onback={backToList}
				ondeleted={() => {
					dirty = false;
					view = { kind: "list" };
					refresh();
				}}
				ondirty={(d) => (dirty = d)}
				onsaving={(s) => (saving = s)}
			/>
		{/key}
	{:else}
		{#if cards}
			<CompanyList
				{cards}
				onopen={(slug) => edit(slug)}
				onadd={() => edit(null)}
				onreveal={reveal}
				onmakedefault={makeDefault}
			/>
		{:else if !error}
			<Loading />
		{/if}
	{/if}
</div>

<Dialog
	open={answer !== null}
	title="Save changes to this company?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
