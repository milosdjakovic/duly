<!--
  BlockSettings: Settings → Invoice blocks. Reusable invoice content, one file each in blocks/
  (docs/vault-format/blocks.md): the list in print order, presets, and one block's form. Saving
  checks the file hasn't changed since it was opened; if it has, the user picks whose version stays.
-->
<script lang="ts">
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { onMount } from "svelte";
	import { ArrowLeft, Pencil, Plus, X } from "@lucide/svelte";
	import { commands, errorText, onVaultChanged, touches } from "$lib/api";
	import { Button, Checkbox, Dialog, Input, Loading, Select, TagInput, Textarea } from "$lib/ui";
	import { usePlaceholders } from "../placeholders.svelte";
	import ProblemList from "../ProblemList.svelte";
	import { copy } from "../record/fields";

	const placeholders = usePlaceholders("text");
	import { useShell } from "../shell.svelte";
	import {
		blankBlock,
		fromDraft,
		parseOrder,
		placementLabel,
		PLACEMENTS,
		ruleSummary,
		toDraft,
		type Block,
		type BlockDraft,
	} from "./draft";

	type Card = {
		slug: string;
		block: Block | null;
		problem: { path: string; message: string; line: number | null } | null;
	};
	type Preset = { slug: string; block: Block };

	let cards = $state<Card[]>([]);
	let loaded = $state(false);
	let error = $state("");
	let presets = $state<Preset[]>([]);
	let groups = $state<string[]>([]);

	let editing = $state<{
		slug: string | null;
		revision: string | null;
		draft: BlockDraft;
		snapshot: string;
	} | null>(null);
	let saving = $state(false);
	let titleError = $state("");
	let orderError = $state("");
	let picking = $state(false);
	let inUse = $state<string[] | null>(null);
	let confirmDelete = $state(false);
	let conflict = $state(false);
	let gone = $state(false);
	let answer = $state<((leave: boolean) => void) | null>(null);

	const readable = $derived(cards.filter((c) => c.block));
	const problems = $derived(cards.flatMap((c) => (c.problem ? [c.problem] : [])));
	const dirty = $derived(
		editing !== null && JSON.stringify(fromDraft(editing.draft)) !== editing.snapshot,
	);

	async function refresh() {
		try {
			cards = (await commands.listBlocks()) as Card[];
			error = "";
		} catch (e) {
			error = errorText(e);
		} finally {
			loaded = true;
		}
	}
	async function loadGroups() {
		try {
			groups = Object.keys((await commands.loadCountryGroups()).groups).sort();
		} catch {
			groups = [];
		}
	}

	onMount(() => {
		refresh();
		loadGroups();
		commands.blockPresets().then((p) => (presets = p as Preset[]));
		return onVaultChanged((paths) => {
			if (touches(paths, "blocks/")) {
				if (!editing) refresh();
				else if (editing.slug && touches(paths, `blocks/${editing.slug}.toml`)) checkGone();
			}
			if (touches(paths, "vault.toml")) loadGroups();
		});
	});

	async function checkGone() {
		if (!editing?.slug) return;
		try {
			await commands.loadBlock(editing.slug);
			gone = false;
		} catch {
			gone = true;
		}
	}

	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	function start(slug: string | null, revision: string | null, block: Block, changed = false) {
		const draft = toDraft(block);
		editing = {
			slug,
			revision,
			draft,
			snapshot: changed ? "" : JSON.stringify(fromDraft(toDraft(block))),
		};
		titleError = "";
		orderError = "";
		picking = false;
		gone = false;
	}
	async function open(slug: string) {
		try {
			const file = await commands.loadBlock(slug);
			start(slug, file.revision, file.block as Block);
		} catch (e) {
			error = errorText(e);
		}
	}
	/** A preset or a blank block: new, not saved until Save. */
	function add(block: Block) {
		start(null, null, copy(block), block.title !== "");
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
		if (!(await mayLeave())) return;
		editing = null;
		refresh();
	}

	/** Called by the top bar's Save and ⌘S. `force`: save over a version written elsewhere. */
	async function save(force = false): Promise<boolean> {
		if (!editing || saving) return false;
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		const d = editing.draft;
		titleError = d.title.trim() ? "" : "A block needs a title.";
		orderError = parseOrder(d.order) === undefined ? "Enter a whole number, like 10." : "";
		if (titleError || orderError) return false;
		saving = true;
		error = "";
		try {
			const result = await commands.saveBlock(
				editing.slug,
				fromDraft(d) as never,
				force ? null : editing.revision,
			);
			if (result.result === "changed_on_disk") {
				conflict = true;
				return false;
			}
			editing = null;
			await refresh();
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			saving = false;
		}
	}
	async function overwrite() {
		conflict = false;
		await save(true);
	}
	async function reload() {
		conflict = false;
		const slug = editing?.slug;
		if (slug) await open(slug);
	}

	async function askDelete() {
		const slug = editing?.slug;
		if (!slug) {
			editing = null;
			return;
		}
		try {
			const uses = await commands.blockUses(slug);
			if (uses.length) inUse = uses;
			else confirmDelete = true;
		} catch (e) {
			error = errorText(e);
		}
	}
	/** Rust checks the uses again and deletes in one step. */
	async function remove() {
		confirmDelete = false;
		const slug = editing?.slug;
		if (!slug) return;
		try {
			const result = await commands.deleteBlock(slug);
			if (result.result === "in_use") inUse = result.paths;
			else {
				editing = null;
				await refresh();
			}
		} catch (e) {
			error = errorText(e);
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

<section aria-label="Invoice blocks" class="flex flex-col gap-4">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}

	{#if editing}
		{@const d = editing.draft}
		<div class="flex items-center gap-3">
			<Button icon variant="tertiary" aria-label="Back to invoice blocks" onclick={back}>
				<ArrowLeft />
			</Button>
			<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">
				{d.title.trim() || "New block"}
			</h2>
		</div>
		{#if gone}
			<p role="status" class="rounded-md border border-border bg-muted p-3 text-sm">
				This block's file was deleted outside the app. Save to keep your version.
			</p>
		{/if}
		<div class="grid gap-4 sm:grid-cols-2">
			<Input
				label="Title"
				autofocus
				bind:value={d.title}
				error={titleError}
				description="Its name in the app; not printed."
			/>
			<Input label="Heading" bind:value={d.heading} description="Optional, printed above it." />
			<Select label="Where it prints" items={PLACEMENTS} bind:value={d.placement} />
			<Input
				label="Order"
				inputmode="numeric"
				bind:value={d.order}
				placeholder="0"
				error={orderError}
				description="Lower prints first among blocks in the same place."
			/>
			<div class="sm:col-span-2">
				<Textarea
					label="Text"
					bind:value={d.text}
					placeholders={placeholders.items}
					description={"Printed as written. Placeholders like {{invoice.number}} are filled in on the invoice."}
				/>
			</div>
		</div>

		<section aria-labelledby="block-fields" class="flex flex-col gap-3">
			<div class="flex flex-col gap-1">
				<h3 id="block-fields" class="text-base font-semibold">Labeled values</h3>
				<p class="text-sm text-muted-foreground">
					Printed as a small table under the text, e.g. "Purpose code: 280".
				</p>
			</div>
			{#each d.fields as field, i (field)}
				<div class="flex items-end gap-2">
					<div class="flex-1">
						<Input aria-label="Label {i + 1}" bind:value={field.label} placeholder="Label" />
					</div>
					<div class="flex-1">
						<Input aria-label="Value {i + 1}" bind:value={field.value} placeholder="Value" />
					</div>
					<Button
						icon
						variant="danger"
						aria-label="Remove value {i + 1}"
						onclick={() => d.fields.splice(i, 1)}
					>
						<X />
					</Button>
				</div>
			{/each}
			<div>
				<Button variant="secondary" onclick={() => d.fields.push({ label: "", value: "" })}>
					<Plus /> Add value
				</Button>
			</div>
		</section>

		<section aria-labelledby="block-when" class="flex flex-col gap-4">
			<div class="flex flex-col gap-1">
				<h3 id="block-when" class="text-base font-semibold">Which invoices get it</h3>
				<p class="text-sm text-muted-foreground">
					Automatic blocks go on every new invoice that matches. Otherwise a client adds it in their
					Invoice blocks. You can change the blocks on any invoice before sending it.
				</p>
			</div>
			<Checkbox label="Add it automatically" bind:checked={d.auto} />
			{#if d.auto}
				<div class="grid gap-4 sm:grid-cols-2">
					<TagInput
						label="Client country is in group"
						bind:values={d.groups}
						placeholder={groups[0] ?? "eu"}
						description={groups.length
							? `Your groups: ${groups.join(", ")} (Settings → Country groups).`
							: "Add groups in Settings → Country groups."}
					/>
					<TagInput label="Client country is" bind:values={d.countries} placeholder="DE" />
					<TagInput label="Client country is not" bind:values={d.notCountries} placeholder="RS" />
					<TagInput label="Invoice currency is" bind:values={d.currencies} placeholder="EUR" />
					<TagInput
						label="Client or invoice tagged"
						bind:values={d.tags}
						description="All empty: every new invoice."
					/>
				</div>
			{/if}
			<Input
				label="Note"
				bind:value={d.source}
				description="Who asked for it or confirmed it. Not printed."
			/>
		</section>

		<section class="flex flex-col items-start gap-2 border-t border-border pt-6">
			<Button variant="danger" onclick={askDelete}>
				{editing.slug === null ? "Discard" : "Delete block"}
			</Button>
		</section>
	{:else}
		<div class="flex items-start justify-between gap-3">
			<p class="max-w-prose text-sm text-muted-foreground">
				Reusable content for invoices: payment instructions, purpose codes, a thank-you line,
				anything the app has no field for. VAT notes come from tax codes, not blocks.
			</p>
			<Button variant="secondary" onclick={() => (picking = true)}><Plus />Add block</Button>
		</div>
		<ProblemList {problems} />
		{#if !loaded}
			<Loading />
		{:else if readable.length === 0}
			<p class="text-sm">No blocks yet. Start from a preset or a blank one.</p>
		{:else}
			<RecordRows label="Invoice blocks" columns="minmax(0,1fr)">
				{#each readable as card (card.slug)}
					{@const b = card.block!}
					<RecordRow
						name={b.title || card.slug}
						main={{ label: "Edit", icon: Pencil, onclick: () => open(card.slug) }}
					>
						<span class="flex min-w-0 flex-col gap-1">
							<span class="font-medium">{b.title || card.slug}</span>
							<span class="text-sm text-muted-foreground">
								{placementLabel(b.placement)} · {ruleSummary(b)}
							</span>
							{#if b.text}
								<span class="clip-lines-2 text-sm whitespace-pre-line text-muted-foreground">
									{b.text}
								</span>
							{/if}
						</span>
					</RecordRow>
				{/each}
			</RecordRows>
		{/if}
	{/if}
</section>

<Dialog bind:open={picking} title="Add a block" description="Start from a preset or a blank block.">
	<ul class="flex flex-col gap-2" aria-label="Presets">
		{#each presets as preset (preset.slug)}
			<li class="flex items-start gap-3 rounded-xl border border-border p-3">
				<div class="flex min-w-0 flex-1 flex-col gap-1">
					<span class="font-medium">{preset.block.title}</span>
					<span class="text-sm whitespace-pre-line text-muted-foreground">
						{preset.block.text}
					</span>
				</div>
				<Button
					variant="secondary"
					aria-label="Add {preset.block.title}"
					onclick={() => add(preset.block)}
				>
					Add
				</Button>
			</li>
		{/each}
	</ul>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => add(blankBlock())}>Blank block</Button>
	{/snippet}
</Dialog>

<Dialog
	open={conflict}
	title="This block changed elsewhere"
	description="Its file changed since you opened it, maybe on another computer or in a text editor."
	onclose={() => (conflict = false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={reload}>Reload and lose my changes</Button>
		<Button onclick={overwrite}>Overwrite with mine</Button>
	{/snippet}
</Dialog>

<Dialog
	bind:open={confirmDelete}
	title="Delete {editing?.draft.title || 'this block'}?"
	description="Invoices that have it keep their own copy. The file goes to the vault's trash."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={inUse !== null}
	title="This block is still in use"
	description="Nothing was deleted. These clients or schedules name it, so it stays."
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
	title="Save changes to this block?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
