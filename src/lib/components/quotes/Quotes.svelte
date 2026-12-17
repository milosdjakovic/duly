<!--
  Quotes (#7): the list, and one quote in the invoice's editor. "New quote" makes a draft and opens
  it. The top bar: Save and PDF; then Send on a draft, Make invoice on a sent or accepted quote
  (it opens the invoice draft in Invoices). The PDF shows on its own in the pane, as in Invoices.
  Same shape as Invoices (invoices/Invoices.svelte), without imports, filters or payments.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { commands, errorText, onVaultChanged, type QuoteCard } from "$lib/api";
	import { Button, Dialog, Loading } from "$lib/ui";
	import { NEW, PDF, type Place } from "../history.svelte";
	import { useShell } from "../shell.svelte";
	import { lastList } from "../lists";
	import InvoiceEditor from "../invoices/InvoiceEditor.svelte";
	import { forgetPdfs } from "../invoices/pdfCache";
	import QuoteList from "./QuoteList.svelte";

	type View =
		| { kind: "list" }
		| { kind: "edit"; path: string; key: number; start: "export" | null; pdf: boolean };
	let view = $state<View>({ kind: "list" });
	let cards = $state<QuoteCard[] | null>(lastList.quotes);
	let error = $state("");
	let dirty = $state(false);
	let status = $state("draft");
	let editor = $state<InvoiceEditor | null>(null);
	let answer = $state<((leave: boolean) => void) | null>(null);
	let opened = 0;
	let zoom = $state(1);
	const backIsTwin = $derived.by(() => {
		const back = shell?.history.behind[0];
		if (view.kind !== "edit" || back?.section !== "quotes") return false;
		return back.record === (view.pdf ? view.path : view.path + PDF);
	});

	async function refresh() {
		try {
			cards = lastList.quotes = await commands.listQuotes();
			error = "";
		} catch (e) {
			cards = lastList.quotes = null;
			error = errorText(e);
		}
	}
	onMount(refresh);
	onMount(() =>
		onVaultChanged((paths) => {
			if (paths.some((p) => !/(^|\/)quotes\//.test(p))) forgetPdfs();
			if (view.kind === "list" && paths.some((p) => /(^|\/)quotes\//.test(p))) refresh();
		}),
	);
	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	function mayLeave(to?: Place): Promise<boolean> {
		if (view.kind !== "edit" || !dirty) return Promise.resolve(true);
		if (to?.section === "quotes" && (to.record === view.path || to.record === view.path + PDF))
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

	function edit(path: string, start: "pdf" | "export" | null = null) {
		dirty = false;
		zoom = 1;
		view =
			start === "pdf"
				? { kind: "edit", path, key: ++opened, start: null, pdf: true }
				: { kind: "edit", path, key: ++opened, start, pdf: false };
	}
	function showPdf(pdf: boolean) {
		if (view.kind === "edit") view.pdf = pdf;
	}
	async function create() {
		try {
			const file = await commands.newQuote(null);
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
	onMount(() =>
		shell?.reopens("quotes", (record) => {
			dirty = false;
			if (record === NEW) create();
			else if (record) {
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
		if (view.kind !== "edit") return shell.here("quotes", null, "Quotes");
		const path = view.path;
		const card = cards?.find((c) => c.path === path);
		const name = card ? `${card.number ?? "Draft quote"} ${card.client_name}` : "Quote";
		if (view.pdf) shell.here("quotes", path + PDF, `PDF of ${name}`);
		else shell.here("quotes", path, name);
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
		shell.actions = view.kind === "edit" ? (view.pdf ? pdfBar : formBar) : null;
		return () => {
			shell.actions = null;
		};
	});
	// The main button: New quote on the list; Send on a draft; Make invoice once sent or accepted.
	$effect(() => {
		if (!shell) return;
		const open = status === "draft" || status === "issued";
		const invoiceable = status === "sent" || status === "accepted" || status === "invoiced";
		shell.primary =
			view.kind === "edit" && view.pdf
				? { label: "Export PDF", onclick: () => editor?.exportPdf() }
				: view.kind === "edit"
					? open
						? { label: "Send", onclick: () => editor?.askSend() }
						: invoiceable
							? { label: "Make invoice", onclick: () => editor?.makeInvoice() }
							: backIsTwin
								? null
								: { label: "PDF", onclick: () => editor?.showPdf(), variant: "secondary" }
					: cards?.length
						? { label: "New quote", onclick: create }
						: null;
		return () => {
			if (shell) shell.primary = null;
		};
	});
</script>

{#snippet pdfBar()}
	{#if !backIsTwin}
		<Button variant="secondary" onclick={() => showPdf(false)}>Details</Button>
	{/if}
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
	{#if !backIsTwin && status !== "declined"}
		<Button variant="secondary" onclick={() => editor?.showPdf()}>PDF</Button>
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
	{:else if cards}
		<QuoteList
			{cards}
			onopen={(p) => edit(p)}
			onpdf={(p) => edit(p, "pdf")}
			onexport={(p) => edit(p, "export")}
			onadd={create}
			onreveal={reveal}
		/>
	{:else if !error}
		<Loading />
	{/if}
</div>

<Dialog
	open={answer !== null}
	title="Save changes to this quote?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
