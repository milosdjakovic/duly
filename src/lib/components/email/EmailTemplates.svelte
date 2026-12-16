<!--
  EmailTemplates: Settings → Email, its Templates section (F044). The invoice email and the reminders, the
  app's or changed in the vault, and my own; each edited with placeholders and previewed as the
  email will look, filled in from my latest invoice (or examples). Files: templates/email/<name>.md.
-->
<script lang="ts">
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { onMount } from "svelte";
	import { ArrowLeft, Pencil, Plus } from "@lucide/svelte";
	import { commands, errorText, type EmailTemplate, type TemplatePreview } from "$lib/api";
	import { Button, Dialog, Input, Loading, Textarea } from "$lib/ui";
	import { usePlaceholders } from "../placeholders.svelte";
	import { useShell } from "../shell.svelte";

	/** Told when an editor opens or closes, so Settings → Email can give it the tab. */
	let { onediting = () => {} }: { onediting?: (on: boolean) => void } = $props();

	const placeholders = usePlaceholders("text");

	let templates = $state<EmailTemplate[]>([]);
	let loaded = $state(false);
	let error = $state("");
	let notice = $state("");
	let editing = $state<EmailTemplate | null>(null);
	let subject = $state("");
	let body = $state("");
	let preview = $state<TemplatePreview | null>(null);
	let previewError = $state("");
	let busy = $state(false);
	let adding = $state(false);
	let newName = $state("");
	let addError = $state("");
	let confirmRemove = $state(false);
	/** Set while "Save changes?" waits for an answer. */
	let answer = $state<((leave: boolean) => void) | null>(null);

	const changed = $derived(!!editing && (subject !== editing.subject || body !== editing.body));
	const titleOf = (t: EmailTemplate) => t.title ?? t.name;
	const stateOf = (t: EmailTemplate) =>
		t.problem
			? "Can't be read"
			: t.built_in
				? t.in_vault
					? "Changed in your vault"
					: "The app's"
				: "Yours";

	async function load() {
		try {
			templates = await commands.emailTemplates();
			error = "";
		} catch (e) {
			error = errorText(e);
		} finally {
			loaded = true;
		}
	}
	onMount(load);

	function open(t: EmailTemplate) {
		editing = t;
		subject = t.subject;
		body = t.body;
		preview = null;
		notice = "";
	}

	// The preview follows the text, a moment after typing stops.
	$effect(() => {
		if (!editing) return;
		const draft = { subject, body };
		const timer = setTimeout(async () => {
			try {
				preview = await commands.emailTemplatePreview(draft, null);
				previewError = "";
			} catch (e) {
				previewError = errorText(e);
			}
		}, 250);
		return () => clearTimeout(timer);
	});

	async function save() {
		if (!editing) return false;
		busy = true;
		try {
			await commands.saveEmailTemplate(editing.name, subject, body);
			await load();
			editing = templates.find((t) => t.name === editing?.name) ?? null;
			notice = "Saved. The next emails use it.";
			error = "";
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	async function remove() {
		if (!editing) return;
		confirmRemove = false;
		busy = true;
		try {
			const own = !editing.built_in;
			await commands.removeEmailTemplate(editing.name);
			await load();
			if (own) {
				editing = null;
				notice = "Template deleted.";
			} else {
				const back = templates.find((t) => t.name === editing?.name);
				if (back) open(back);
				notice = "Back to the app's template.";
			}
			error = "";
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	async function add() {
		try {
			const name = await commands.createEmailTemplate(newName);
			adding = false;
			newName = "";
			await load();
			const t = templates.find((x) => x.name === name);
			if (t) open(t);
		} catch (e) {
			addError = errorText(e);
		}
	}

	function mayLeave(): Promise<boolean> {
		if (!changed) return Promise.resolve(true);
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
		if (await mayLeave()) {
			editing = null;
			notice = "";
		}
	}

	function onkeydown(e: KeyboardEvent) {
		if (editing && e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			save();
		}
	}

	const shell = useShell();
	// Only while editing: Settings → Email shows this beside another screen that may be editing.
	$effect(() => {
		if (!shell || !editing) return;
		shell.guard = mayLeave;
		shell.actions = formBar;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
			if (shell.actions === formBar) shell.actions = null;
		};
	});
	$effect(() => {
		if (!shell || !editing) return;
		const bar = { label: "Save", onclick: () => save(), disabled: !changed || busy, title: "Save (⌘S)" };
		shell.primary = bar;
		return () => {
			if (shell.primary === bar) shell.primary = null;
		};
	});
	$effect(() => onediting(editing !== null));
</script>

<svelte:window {onkeydown} />

{#snippet formBar()}
	{#if changed}
		<span class="size-2 rounded-full bg-foreground/60" role="status" aria-label="Unsaved changes"
		></span>
	{/if}
{/snippet}

<div class="flex flex-col gap-4">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}
	{#if notice}
		<p role="status" class="rounded-md border border-border p-3 text-sm">{notice}</p>
	{/if}

	{#if editing}
		<div class="flex items-center gap-3">
			<Button icon variant="tertiary" aria-label="Back to email templates" onclick={back}>
				<ArrowLeft />
			</Button>
			<h2 class="min-w-0 flex-1 text-xl font-semibold break-words">{titleOf(editing)}</h2>
		</div>
		<p class="text-sm text-muted-foreground">
			templates/email/{editing.name}.md{editing.used_by.length
				? `. Used by ${editing.used_by.join(", ")}.`
				: ""}
		</p>
		{#if editing.problem}
			<p role="alert" class="text-sm text-destructive">{editing.problem}</p>
		{/if}
		<div class="grid gap-6 lg:grid-cols-2">
			<div class="flex flex-col gap-4">
				<Input label="Subject" bind:value={subject} placeholders={placeholders.items} />
				<Textarea
					label="Message"
					bind:value={body}
					rows={12}
					placeholders={placeholders.items}
					description="Markdown: **bold**, *italic*, lists and links. The company's email signature (Companies) is added under it."
				/>
				{#if preview?.warnings.length}
					<ul class="list-disc pl-5 text-sm text-destructive" aria-label="Template warnings">
						{#each preview.warnings as w (w)}<li>{w}</li>{/each}
					</ul>
				{/if}
				<div class="flex flex-wrap gap-2">
					{#if editing.built_in && editing.in_vault}
						<Button variant="secondary" disabled={busy} onclick={() => (confirmRemove = true)}>
							Use the app's
						</Button>
					{:else if !editing.built_in}
						<Button variant="danger" disabled={busy} onclick={() => (confirmRemove = true)}>
							Delete template
						</Button>
					{/if}
				</div>
			</div>
			<section aria-label="Email preview" class="flex flex-col gap-2">
				<h3 class="font-semibold">Preview</h3>
				{#if previewError}
					<p role="alert" class="text-sm text-destructive">{previewError}</p>
				{:else if !preview}
					<Loading />
				{:else}
					<p class="text-sm text-muted-foreground">
						{preview.invoice
							? `Filled in from ${preview.invoice}.`
							: "Filled in with examples: there are no invoices yet."}
					</p>
					<p class="text-sm">
						<span class="text-muted-foreground">Subject:</span>
						<span class="font-medium">{preview.subject}</span>
					</p>
					<div class="rounded-xl border border-border bg-muted p-2">
						<iframe
							title="Email"
							sandbox=""
							srcdoc={preview.html}
							class="h-[52vh] w-full rounded-lg border-0"
						></iframe>
					</div>
				{/if}
			</section>
		</div>
	{:else}
		<div class="flex items-start justify-between gap-3">
			<p class="max-w-prose text-sm text-muted-foreground">
				The emails invoices and reminders go with. A client or company can pick its own. Each is a
				file in templates/email/ in your vault.
			</p>
			<Button
				variant="secondary"
				onclick={() => {
					adding = true;
					addError = "";
				}}
			>
				<Plus />New template
			</Button>
		</div>
		{#if !loaded}
			<Loading />
		{:else}
			<RecordRows label="Email templates" columns="minmax(0,1fr)">
				{#each templates as t (t.name)}
					<RecordRow
						name={titleOf(t)}
						main={{ label: "Edit", icon: Pencil, onclick: () => open(t) }}
					>
						<span class="flex min-w-0 flex-col gap-1">
							<span class="font-medium">{titleOf(t)}</span>
							<span class="text-sm break-words text-muted-foreground">
								{stateOf(t)}{t.subject ? `. ${t.subject}` : ""}
							</span>
						</span>
					</RecordRow>
				{/each}
			</RecordRows>
		{/if}
	{/if}
</div>

<Dialog
	bind:open={adding}
	title="New email template"
	description="It starts as a copy of the invoice email. Pick it for a client or company in their Email settings."
>
	<Input label="Name" bind:value={newName} placeholder="Weekly retainer" error={addError} />
	{#snippet footer()}
		<Button disabled={!newName.trim()} onclick={add}>Add template</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={confirmRemove}
	title={editing?.built_in
		? "Use the app's template?"
		: `Delete ${editing ? titleOf(editing) : ""}?`}
	description={editing?.built_in
		? "Your changes to it leave the vault, and the app's text is used again."
		: "Its file goes to the vault's trash."}
>
	{#snippet footer()}
		<Button variant={editing?.built_in ? "primary" : "danger"} onclick={remove}>
			{editing?.built_in ? "Use the app's" : "Delete"}
		</Button>
	{/snippet}
</Dialog>

<Dialog
	open={answer !== null}
	title="Save changes to this template?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
