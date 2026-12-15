<!--
  Invoices: the register, and one invoice's editor. "New invoice" makes a draft and opens it.
  The top bar: Save, PDF, then Send (a draft, or a numbered invoice not sent yet; decision 0023).
  The PDF shows on its own in the whole pane, a place of its own in back and forward: Back closes
  it (to the editor, edits kept, or to the list it came from); its top bar has the zoom and Export
  PDF. A sent invoice's row opens its PDF. No button repeats Back: the PDF's Details shows only
  when Back isn't the invoice, and the invoice's PDF only when Back isn't its PDF.
  Leaving with unsaved edits asks.
  Same shape as Services (services/).
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { commands, errorText, onVaultChanged, type InvoiceCard } from "$lib/api";
	import { Minus, MoveHorizontal, Plus } from "@lucide/svelte";
	import { Button, ButtonGroup, Dialog, Loading } from "$lib/ui";
	import { IMPORT, NEW, PDF, type Place } from "../history.svelte";
	import { useShell } from "../shell.svelte";
	import { lastList } from "../lists";
	import InvoiceEditor from "./InvoiceEditor.svelte";
	import { stepZoom, ZOOM_MAX, ZOOM_MIN } from "./PdfPages.svelte";
	import { forgetPdfs } from "./pdfCache";
	import InvoiceList from "./InvoiceList.svelte";
	import ImportDialog from "./ImportDialog.svelte";
	import SendManyDialog from "./SendManyDialog.svelte";

	type View =
		| { kind: "list" }
		| { kind: "edit"; path: string; key: number; start: "export" | "pay" | null; pdf: boolean };
	let view = $state<View>({ kind: "list" });
	let cards = $state<InvoiceCard[] | null>(lastList.invoices);
	let error = $state("");
	let dirty = $state(false);
	let status = $state("draft");
	let editor = $state<InvoiceEditor | null>(null);
	let answer = $state<((leave: boolean) => void) | null>(null);
	let opened = 0;
	let importing = $state(false);
	let sendingMany = $state(false);
	const drafts = $derived((cards ?? []).filter((c) => c.status === "draft" && !c.problem));
	let notice = $state("");
	/** The PDF's zoom: 1 fits the pane's width. Each invoice opens fitted. */
	let zoom = $state(1);
	/** Back leads to this invoice's other face (its PDF, or its details): no button for it then. */
	const backIsTwin = $derived.by(() => {
		const back = shell?.history.behind[0];
		if (view.kind !== "edit" || back?.section !== "invoices") return false;
		return back.record === (view.pdf ? view.path : view.path + PDF);
	});

	async function refresh() {
		try {
			cards = lastList.invoices = await commands.listInvoices();
			error = "";
		} catch (e) {
			cards = lastList.invoices = null;
			error = errorText(e);
		}
	}
	onMount(refresh);
	// Company names for the list's company filter; without them it shows file names.
	let companyNames = $state<Record<string, string>>({});
	onMount(() => {
		Promise.resolve()
			.then(() => commands.listCompanies())
			.then(
				(list) => (companyNames = Object.fromEntries((list ?? []).map((c) => [c.slug, c.name]))),
			)
			.catch(() => {});
	});
	onMount(() =>
		onVaultChanged((paths) => {
			// A company, client or template may print differently now (an invoice's own file is
			// in its PDF's key already).
			if (paths.some((p) => !/(^|\/)(drafts|invoices)\//.test(p))) forgetPdfs();
			if (view.kind === "list" && paths.some((p) => /(^|\/)(drafts|invoices)\//.test(p))) refresh();
		}),
	);

	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	/** Asked before leaving; going between the open invoice and its own PDF isn't leaving. */
	function mayLeave(to?: Place): Promise<boolean> {
		if (view.kind !== "edit" || !dirty) return Promise.resolve(true);
		if (to?.section === "invoices" && (to.record === view.path || to.record === view.path + PDF))
			return Promise.resolve(true);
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
		const saved = (await editor?.save()) ?? false;
		resolve?.(saved);
		if (saved) dirty = false;
	}

	function edit(path: string, start: "pdf" | "export" | "pay" | null = null) {
		dirty = false;
		zoom = 1;
		view =
			start === "pdf"
				? { kind: "edit", path, key: ++opened, start: null, pdf: true }
				: { kind: "edit", path, key: ++opened, start, pdf: false };
	}
	/** Shows or closes the PDF of the invoice open now (the editor stays, with its edits). */
	function showPdf(pdf: boolean) {
		if (view.kind === "edit") view.pdf = pdf;
	}
	async function create() {
		try {
			const file = await commands.newInvoice(null);
			edit(file.path);
		} catch (e) {
			error = errorText(e);
		}
	}
	async function reveal(path: string) {
		try {
			await commands.revealInvoice(path);
		} catch (e) {
			error = errorText(e);
		}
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
		shell?.reopens("invoices", (record) => {
			dirty = false;
			// From the command palette: make a draft, or open the import over the list.
			if (record === NEW) create();
			else if (record === IMPORT) {
				view = { kind: "list" };
				refresh();
				importing = true;
			} else if (record) {
				// The same invoice, with or without its PDF: no reload, unsaved edits stay.
				const pdf = record.endsWith(PDF);
				const path = pdf ? record.slice(0, -PDF.length) : record;
				if (view.kind === "edit" && view.path === path) showPdf(pdf);
				else edit(path, pdf ? "pdf" : null);
			} else {
				view = { kind: "list" };
				refresh();
			}
		}),
	);
	$effect(() => {
		if (!shell) return;
		if (view.kind !== "edit") return shell.here("invoices", null, "Invoices");
		const path = view.path;
		const card = cards?.find((c) => c.path === path);
		const name = card ? `${card.number ?? "Draft"} ${card.client_name}` : "Invoice";
		if (view.pdf) shell.here("invoices", path + PDF, `PDF of ${name}`);
		else shell.here("invoices", path, name);
	});
	// A draft made elsewhere (a client's "New invoice") opens straight away.
	$effect(() => {
		const path = shell?.invoiceToOpen;
		if (!path || !shell) return;
		shell.invoiceToOpen = null;
		edit(path);
	});
	$effect(() => {
		if (!shell) return;
		shell.guard = mayLeave;
		return () => {
			if (shell.guard === mayLeave) shell.guard = null;
		};
	});
	$effect(() => {
		if (!shell) return;
		shell.actions =
			view.kind === "edit" ? (view.pdf ? pdfBar : formBar) : cards?.length ? listBar : null;
		return () => {
			shell.actions = null;
		};
	});
	// The main button: New invoice on the list; Send on a draft, or its PDF once sent.
	$effect(() => {
		if (!shell) return;
		const open = status === "draft" || status === "issued";
		shell.primary =
			view.kind === "edit" && view.pdf
				? { label: "Export PDF", onclick: () => editor?.exportPdf() }
				: view.kind === "edit"
					? open
						? { label: "Send", onclick: () => editor?.askSend() }
						: backIsTwin
							? null
							: { label: "PDF", onclick: () => editor?.showPdf(), variant: "secondary" }
					: cards?.length
						? { label: "New invoice", onclick: create }
						: null;
		return () => {
			if (shell) shell.primary = null;
		};
	});
</script>

{#snippet listBar()}
	{#if drafts.length > 1}
		<Button variant="secondary" onclick={() => (sendingMany = true)}>Send drafts</Button>
	{/if}
	<Button variant="secondary" onclick={() => (importing = true)}>Import</Button>
{/snippet}

{#snippet pdfBar()}
	{#if !backIsTwin}
		<Button variant="secondary" onclick={() => showPdf(false)}>Details</Button>
	{/if}
	<span aria-label="Zoom level" class="min-w-12 text-right text-sm text-muted-foreground tabular-nums">
		{Math.round(zoom * 100)}%
	</span>
	<ButtonGroup label="Zoom">
		<Button
			icon
			variant="tertiary"
			aria-label="Zoom out"
			disabled={zoom <= ZOOM_MIN}
			onclick={() => (zoom = stepZoom(zoom, -1))}><Minus /></Button
		>
		<Button
			icon
			variant="tertiary"
			aria-label="Fit to width"
			title="Fit to width"
			onclick={() => (zoom = 1)}><MoveHorizontal /></Button
		>
		<Button
			icon
			variant="tertiary"
			aria-label="Zoom in"
			disabled={zoom >= ZOOM_MAX}
			onclick={() => (zoom = stepZoom(zoom, 1))}><Plus /></Button
		>
	</ButtonGroup>
{/snippet}

{#snippet formBar()}
	{#if dirty}
		<span class="size-2 rounded-full bg-foreground/60" role="status" aria-label="Unsaved changes"
		></span>
	{/if}
	{#if status === "draft" || status === "issued"}
		<Button variant="secondary" disabled={!dirty} onclick={() => editor?.save()} title="Save (⌘S)">
			Save
		</Button>
	{/if}
	{#if (status === "draft" || status === "issued") && !backIsTwin}
		<Button variant="secondary" onclick={() => editor?.showPdf()}>PDF</Button>
	{/if}
{/snippet}

<div class="flex flex-col gap-6">
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}
	{#if view.kind === "edit"}
		{#key view.key}
			<InvoiceEditor
				bind:this={editor}
				path={view.path}
				start={view.start}
				pdf={view.pdf}
				onpdf={showPdf}
				bind:zoom
				onback={backToList}
				onmoved={(p) => view.kind === "edit" && (view.path = p)}
				ondirty={(d) => (dirty = d)}
				onstatus={(s) => (status = s)}
			/>
		{/key}
	{:else}
		{#if notice}
			<div
				role="status"
				aria-label="Done"
				class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
			>
				<p class="min-w-0 flex-1">{notice}</p>
				<Button variant="secondary" onclick={() => (notice = "")}>OK</Button>
			</div>
		{/if}
		{#if cards}
			<InvoiceList
				{cards}
				companies={companyNames}
				onopen={(p) => edit(p)}
				onpdf={(p) => edit(p, "pdf")}
				onexport={(p) => edit(p, "export")}
				onpay={(p) => edit(p, "pay")}
				onadd={create}
				onimport={() => (importing = true)}
				onreveal={reveal}
			/>
		{:else if !error}
			<Loading />
		{/if}
	{/if}
</div>

<ImportDialog
	bind:open={importing}
	onimported={(n) => {
		notice = n === 1 ? "Imported 1 invoice." : `Imported ${n} invoices.`;
		refresh();
	}}
/>

<Dialog
	open={answer !== null}
	title="Save changes to this invoice?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>

<SendManyDialog bind:open={sendingMany} {drafts} onsent={refresh} />
