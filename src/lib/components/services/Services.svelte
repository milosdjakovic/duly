<!--
  Services: the price list, and one service's form. Leaving the form with unsaved changes asks
  first. Same shape as Clients (clients/).
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { commands, errorText, onVaultChanged, touches, type ServiceCard } from "$lib/api";
	import { Button, Dialog, Loading } from "$lib/ui";
	import { NEW } from "../history.svelte";
	import { useShell } from "../shell.svelte";
	import ServiceForm from "./ServiceForm.svelte";
	import ServiceList from "./ServiceList.svelte";
	import { lastList } from "../lists";

	type View = { kind: "list" } | { kind: "edit"; slug: string | null; key: number };
	let view = $state<View>({ kind: "list" });
	let cards = $state<ServiceCard[] | null>(lastList.services);
	let error = $state("");
	let dirty = $state(false);
	let saving = $state(false);
	let form = $state<ServiceForm | null>(null);
	let answer = $state<((leave: boolean) => void) | null>(null);
	let opened = 0;

	async function refresh() {
		try {
			cards = lastList.services = (await commands.listServices()).cards;
			error = "";
		} catch (e) {
			cards = lastList.services = null;
			error = errorText(e);
		}
	}
	onMount(refresh);

	// Outside changes: the list reloads; an open service decides for itself (ServiceForm.outside).
	onMount(() =>
		onVaultChanged((paths) => {
			if (view.kind === "edit") form?.outside(paths);
			else if (touches(paths, "services.toml")) refresh();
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
		answer?.(false);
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

	const shell = useShell();
	// Back and forward: say where this is, and reopen a place they return to.
	onMount(() =>
		shell?.reopens("services", (record) => {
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
		if (view.kind !== "edit") return shell.here("services", null, "Services");
		const slug = view.slug;
		if (!slug) return shell.here("services", NEW, "New service");
		shell.here("services", slug, cards?.find((c) => c.slug === slug)?.name ?? slug);
	});
	$effect(() => {
		if (!shell) return;
		shell.guard = mayLeave;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
		};
	});
	// The top bar's actions: "New service" on the list, Save on a service.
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
					? { label: "New service", onclick: () => edit(null) }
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
			<ServiceForm
				bind:this={form}
				slug={view.slug}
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
			<ServiceList {cards} onopen={(slug) => edit(slug)} onadd={() => edit(null)} />
		{:else if !error}
			<Loading />
		{/if}
	{/if}
</div>

<Dialog
	open={answer !== null}
	title="Save changes to this service?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
