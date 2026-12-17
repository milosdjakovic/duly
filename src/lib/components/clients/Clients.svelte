<!--
  Clients: the list of the user's clients, and one client's form. Leaving the form (Back, or
  another section) with unsaved changes asks first. Same shape as Companies (companies/).
-->
<script lang="ts">
	import { onMount } from "svelte";
	import {
		commands,
		errorText,
		onVaultChanged,
		pickFolder,
		touches,
		type ClientCard,
		type StatementFrom,
	} from "$lib/api";
	import { Button, Dialog, Loading } from "$lib/ui";
	import { NEW } from "../history.svelte";
	import { useShell } from "../shell.svelte";
	import { lastList } from "../lists";
	import ClientForm from "./ClientForm.svelte";
	import ClientList from "./ClientList.svelte";

	type View = { kind: "list" } | { kind: "edit"; slug: string | null; key: number };
	let view = $state<View>({ kind: "list" });
	let cards = $state<ClientCard[] | null>(lastList.clients);
	let error = $state("");
	let dirty = $state(false);
	let saving = $state(false);
	let form = $state<ClientForm | null>(null);
	let answer = $state<((leave: boolean) => void) | null>(null);
	let opened = 0;

	async function refresh() {
		try {
			cards = lastList.clients = await commands.listClients();
			error = "";
		} catch (e) {
			error = errorText(e);
		}
	}
	onMount(refresh);

	// Outside changes: the list reloads; an open client decides for itself (ClientForm.outside).
	onMount(() =>
		onVaultChanged((paths) => {
			if (view.kind === "edit") form?.outside(paths);
			else if (touches(paths, "clients/")) refresh();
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

	async function newInvoice(slug: string) {
		try {
			const file = await commands.newInvoice(slug);
			shell?.openInvoice(file.path);
		} catch (e) {
			error = errorText(e);
		}
	}

	let saved = $state("");
	/** A client owing to two of my companies: which one the statement is from. */
	let choosing = $state<{ slug: string; name: string; from: StatementFrom[] } | null>(null);

	/** A client's statement (#9): what they still owe, as a PDF in a folder I pick. */
	async function statement(slug: string) {
		error = "";
		saved = "";
		const name = cards?.find((c) => c.slug === slug)?.name ?? slug;
		try {
			const from = await commands.statementCompanies(slug);
			if (from.length === 0) saved = `${name} owes nothing: there's no statement to make.`;
			else if (from.length === 1) await saveStatement(slug, from[0].identity);
			else choosing = { slug, name, from };
		} catch (e) {
			error = errorText(e);
		}
	}

	async function saveStatement(slug: string, identity: string) {
		choosing = null;
		try {
			const folder = await pickFolder("Save the statement in");
			if (!folder) return;
			saved = `Saved ${await commands.saveStatement(slug, identity, folder)}`;
		} catch (e) {
			error = errorText(e);
		}
	}

	async function reveal(slug: string) {
		try {
			await commands.revealClient(slug);
		} catch (e) {
			error = errorText(e);
		}
	}

	const shell = useShell();
	// Back and forward: say where this is, and reopen a place they return to.
	onMount(() =>
		shell?.reopens("clients", (record) => {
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
		if (view.kind !== "edit") return shell.here("clients", null, "Clients");
		const slug = view.slug;
		if (!slug) return shell.here("clients", NEW, "New client");
		shell.here("clients", slug, cards?.find((c) => c.slug === slug)?.name ?? slug);
	});
	$effect(() => {
		if (!shell) return;
		shell.guard = mayLeave;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
		};
	});
	// The top bar's actions: "New client" on the list, Save on a client.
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
					? { label: "New client", onclick: () => edit(null) }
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
	{#if saved && view.kind === "list"}
		<p role="status" class="rounded-md border border-border bg-muted p-3 text-sm">{saved}</p>
	{/if}
	{#if view.kind === "edit"}
		{#key view.key}
			<ClientForm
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
			<ClientList
				{cards}
				onopen={(slug) => edit(slug)}
				onadd={() => edit(null)}
				onreveal={reveal}
				onnewinvoice={newInvoice}
				onstatement={statement}
			/>
		{:else if !error}
			<Loading />
		{/if}
	{/if}
</div>

<Dialog
	open={answer !== null}
	title="Save changes to this client?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>

<Dialog
	open={choosing !== null}
	title={`Statement for ${choosing?.name ?? ""}`}
	description="They owe to more than one of your companies: a statement is from one."
	onclose={() => (choosing = null)}
>
	<div class="flex flex-col items-start gap-2">
		{#each choosing?.from ?? [] as f (f.identity)}
			<Button
				variant="secondary"
				onclick={() => choosing && saveStatement(choosing.slug, f.identity)}
			>
				From {f.name}
			</Button>
		{/each}
	</div>
</Dialog>
