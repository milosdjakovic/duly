<!--
  Schedules: the invoices made again and again, and one schedule's form. From the list: bill the
  periods not billed yet, a range, or the next one now; each makes drafts and shows them in
  Invoices. Same shape as Services (services/).
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { lastList } from "../lists";
	import {
		commands,
		errorText,
		onVaultChanged,
		touches,
		type InvoiceCard,
		type PeriodView,
		type ScheduleCard,
	} from "$lib/api";
	import { Button, Dialog, Loading } from "$lib/ui";
	import { NEW } from "../history.svelte";
	import { useShell } from "../shell.svelte";
	import BillDialog from "./BillDialog.svelte";
	import SendManyDialog from "../invoices/SendManyDialog.svelte";
	import ScheduleForm from "./ScheduleForm.svelte";
	import ScheduleList from "./ScheduleList.svelte";

	type View = { kind: "list" } | { kind: "edit"; slug: string | null; key: number };
	let view = $state<View>({ kind: "list" });
	let cards = $state<ScheduleCard[] | null>(lastList.schedules);
	let error = $state("");
	let notice = $state("");
	let dirty = $state(false);
	let saving = $state(false);
	let form = $state<ScheduleForm | null>(null);
	let answer = $state<((leave: boolean) => void) | null>(null);
	let billing = $state<ScheduleCard | null>(null);
	let billOpen = $state(false);
	let range = $state(false);
	/** Only these periods in the bill dialog (the next one, when a quantity is asked). */
	let only = $state<PeriodView[] | undefined>(undefined);
	let madePaths = $state<string[]>([]);
	let toSend = $state<InvoiceCard[]>([]);
	let sending = $state(false);
	let opened = 0;
	const shell = useShell();
	// Back and forward: say where this is, and reopen a place they return to.
	onMount(() =>
		shell?.reopens("schedules", (record) => {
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
		if (view.kind !== "edit") return shell.here("schedules", null, "Schedules");
		const slug = view.slug;
		if (!slug) return shell.here("schedules", NEW, "New schedule");
		shell.here("schedules", slug, cards?.find((c) => c.slug === slug)?.name ?? slug);
	});

	async function refresh() {
		try {
			cards = lastList.schedules = await commands.listSchedules();
			error = "";
		} catch (e) {
			cards = lastList.schedules = null;
			error = errorText(e);
		}
	}
	onMount(refresh);
	onMount(() =>
		onVaultChanged((paths) => {
			if (view.kind === "list" && (touches(paths, "schedules/") || touches(paths, "clients/")))
				refresh();
		}),
	);

	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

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
		notice = "";
		view = { kind: "edit", slug, key: ++opened };
	}

	function bill(c: ScheduleCard, asRange: boolean, periods?: PeriodView[]) {
		billing = c;
		range = asRange;
		only = periods;
		billOpen = true;
	}
	async function next(c: ScheduleCard) {
		error = "";
		// A quantity to ask: the next period goes through the bill dialog's question.
		if (c.asks.length && c.cadence !== "none" && c.next) return bill(c, false, [c.next]);
		try {
			const starts = c.cadence === "none" || !c.next ? [] : [c.next.start];
			made(await commands.generateInvoices(c.slug, starts, {}));
		} catch (e) {
			error = errorText(e);
		}
	}
	async function sendMade() {
		try {
			const all = await commands.listInvoices();
			toSend = all.filter((c) => madePaths.includes(c.path) && c.status === "draft");
			sending = toSend.length > 0;
		} catch (e) {
			error = errorText(e);
		}
	}
	function made(paths: string[]) {
		refresh();
		if (paths.length === 1 && shell) {
			shell.openInvoice(paths[0]);
			return;
		}
		madePaths = paths;
		notice = `${paths.length} drafts made. They're at the top of Invoices, ready to check and send.`;
	}

	$effect(() => {
		if (!shell) return;
		shell.guard = mayLeave;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
		};
	});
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
					? { label: "New schedule", onclick: () => edit(null) }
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
			<ScheduleForm
				bind:this={form}
				slug={view.slug}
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
		{#if notice}
			<p
				role="status"
				class="flex flex-wrap items-center gap-3 rounded-md border border-border p-3 text-sm"
			>
				{notice}
				<Button variant="secondary" onclick={sendMade}>Send them</Button>
				<Button variant="secondary" onclick={() => shell?.go("invoices")}>Open Invoices</Button>
			</p>
		{/if}
		{#if cards}
			<ScheduleList
				{cards}
				onopen={edit}
				onadd={() => edit(null)}
				onbill={(c) => bill(c, false)}
				onrange={(c) => bill(c, true)}
				onnext={next}
			/>
		{:else if !error}
			<Loading />
		{/if}
	{/if}
</div>

<SendManyDialog
	bind:open={sending}
	drafts={toSend}
	preselect
	onsent={() => {
		notice = "";
		refresh();
	}}
/>

{#if billing}
	<BillDialog bind:open={billOpen} card={billing} {range} {only} onmade={made} />
{/if}

<Dialog
	open={answer !== null}
	title="Save changes to this schedule?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
