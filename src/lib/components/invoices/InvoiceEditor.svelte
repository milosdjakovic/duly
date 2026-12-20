<!--
  InvoiceEditor: one invoice. A draft: who it's for, dates, lines, blocks, notes; everything around
  it (both parties, tax, totals, due date, bank account) is worked out by Rust as you type and shown
  as it will print. Not sent (numbered, e.g. from an earlier version): lines, dates of supply and
  due, blocks and notes can still be fixed. Sent: read-only. Save (top bar, ⌘S), PDF and Send are
  called by the parent's top bar; Send numbers the invoice, saves its PDF and marks it sent
  (decisions 0023, 0024). PDF shows the pages Rust renders, with Export PDF to a picked folder.
-->
<script lang="ts">
	const LINE_GRID = "sm:grid-cols-[5rem_7rem_8rem_9rem_minmax(0,1fr)]";
	import { onMount, tick, untrack } from "svelte";
	import { ChevronDown, Minus, MoveHorizontal, Plus, SlidersHorizontal, X } from "@lucide/svelte";
	import {
		commands,
		errorText,
		onVaultChanged,
		pickFolder,
		type Computed,
		type FirstNumber,
		type Invoice,
		type InvoiceFile,
		type Line,
		type Need,
		type NewPayment,
	} from "$lib/api";
	import { Button, ButtonGroup, Combobox, Dialog, Input, Loading, Select, Textarea } from "$lib/ui";
	import { usePlaceholders } from "../placeholders.svelte";
	import { currencyItems } from "$lib/data/countries";
	import { formatMoney, moneyInput, parseMoney } from "$lib/money";
	import { formatDate, parseQuantity, percent, rangeText, statusLabel } from "./format";
	import PdfPages, { stepZoom, ZOOM_MAX, ZOOM_MIN } from "./PdfPages.svelte";
	import { cachedPdf, keepPdf } from "./pdfCache";
	import SendDialog, { type Message } from "./SendDialog.svelte";
	import { useShell } from "../shell.svelte";
	import Payments from "./Payments.svelte";

	const placeholders = usePlaceholders("number");

	let {
		path: initialPath,
		onback,
		onmoved,
		ondirty,
		onstatus,
		start = null,
		pdf = false,
		onpdf,
		zoom = $bindable(1),
	}: {
		path: string;
		/** Opened from the list to export its PDF or mark it paid. */
		start?: "export" | "pay" | null;
		/** Shows the invoice as its PDF, on its own in the pane, instead of the form (which stays,
		 *  hidden, with its edits). */
		pdf?: boolean;
		/** Asks for the PDF to be shown (true) or closed; whoever shows this editor decides. */
		onpdf: (pdf: boolean) => void;
		/** The PDF's zoom: 1 is as wide as the pane. */
		zoom?: number;
		onback: () => void;
		/** Issuing moves the file; the new path. */
		onmoved: (path: string) => void;
		ondirty: (dirty: boolean) => void;
		onstatus: (status: string) => void;
	} = $props();

	type Row = { qty: string; rate: string; amount: string };

	// svelte-ignore state_referenced_locally
	let path = $state(initialPath);
	let inv = $state<Invoice | null>(null);
	let computed = $state<Computed | null>(null);
	let rows = $state<Row[]>([]);
	let revision = $state("");
	let snapshot = $state("");
	let error = $state("");
	let changed = $state(false);
	let owed = $state(0);
	/** The currency money arrives in, when not the invoice's own (F043). */
	let receivedIn = $state<string | null>(null);
	/** What its sent credit notes take off; while any do, it's neither cancelled nor unlocked. */
	let credited = $state(0);
	let overdue = $state(false);
	let payments = $state<ReturnType<typeof Payments> | null>(null);
	let payError = $state("");
	let busy = $state(false);
	let need = $state<Need | null>(null);
	let confirmSend = $state(false);
	// The PDF: its pages (null while being made), shown on its own or in the Send dialog.
	let pages = $state<string[] | null>(null);
	let pagesError = $state("");
	let notice = $state("");
	// The Send dialog: its error, and what a number question interrupted.
	let sendError = $state("");
	let sendDialog = $state<SendDialog | null>(null);
	let resumeWith = $state<((first: FirstNumber) => void) | null>(null);
	let replaceFile = $state<{ file: string; folder: string } | null>(null);
	let confirmDelete = $state(false);
	// A reminder about this sent invoice (F016).
	let remindOpen = $state(false);
	let remindError = $state("");
	const reminders = $derived((inv?.history ?? []).filter((h) => h.event === "reminded").length);
	// Correcting a sent invoice: which one I'm doing, and why.
	let correcting = $state<"cancel" | "unlock" | null>(null);
	let reason = $state("");
	let correctError = $state("");
	let clients = $state<{ value: string; label: string }[]>([]);
	let taxCodes = $state<{ value: string; label: string }[]>([]);
	let services = $state<{ value: string; label: string }[]>([]);
	let blocks = $state<{ value: string; label: string }[]>([]);
	let addService = $state("");
	let addBlock = $state("");
	let recheck = $state(0);

	// The first-number question (decision 0022).
	let firstSeq = $state("1");
	let firstFormat = $state("");
	let customPattern = $state("");

	// A numbered file marked "draft" (the meaning before issuing existed) is issued (Rust: state()).
	const status = $derived(
		inv?.number && (!inv.status || inv.status === "draft") ? "issued" : inv?.status || "draft",
	);
	const draft = $derived(status === "draft");
	const locked = $derived(!draft && status !== "issued");
	const currency = $derived(computed?.currency ?? null);
	const dirty = $derived(inv !== null && JSON.stringify(inv) !== snapshot);
	$effect(() => ondirty(dirty));
	$effect(() => onstatus(status));

	const shell = useShell();
	const creditNote = $derived(inv?.kind === "credit_note");
	/** A quote (#7): the same form, valid until a day, never paid; answered, then invoiced. */
	const quote = $derived(inv?.kind === "quote");
	const noun = $derived(quote ? "quote" : creditNote ? "credit note" : "invoice");
	const title = $derived(inv?.number ?? `Draft ${noun}`);
	/** A sent invoice can get a credit note: paid or not, never a credit note itself. */
	const creditable = $derived(
		!creditNote && !quote && ["sent", "partially_paid", "paid"].includes(status),
	);
	/** Marks a sent quote accepted or declined. */
	export async function answer(accepted: boolean) {
		busy = true;
		error = "";
		try {
			const r = await commands.answerQuote(path, revision, accepted);
			if (r.kind === "saved") show(r.file as InvoiceFile);
			else changed = true;
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
	/** An invoice draft from this quote, opened in Invoices. */
	export async function makeInvoice() {
		if (dirty && !(await save())) return;
		busy = true;
		error = "";
		try {
			const r = await commands.invoiceFromQuote(path, revision);
			if (r.kind === "made") {
				show(r.quote as InvoiceFile);
				shell?.openInvoice((r.draft as InvoiceFile).path);
			} else changed = true;
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
	async function makeCreditNote() {
		busy = true;
		error = "";
		try {
			const note = await commands.makeCreditNote(path);
			shell?.openInvoice(note.path);
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	function show(file: InvoiceFile) {
		path = file.path;
		inv = structuredClone(file.invoice) as Invoice;
		inv.lines ??= [];
		inv.blocks ??= [];
		computed = file.computed as Computed;
		revision = file.revision;
		owed = file.owed ?? 0;
		receivedIn = file.received_in ?? null;
		credited = file.credited ?? 0;
		overdue = file.overdue;
		snapshot = JSON.stringify(inv);
		rows = (inv.lines ?? []).map((l) => rowOf(l, (file.computed as Computed).currency));
		openAsShown(inv.lines ?? []);
		rowsCurrency = (file.computed as Computed).currency ?? null;
		changed = false;
	}

	// Rates and amounts are typed in the invoice's currency. When it changes (another client, or
	// chosen here), what was typed is read again in the new one, so "100.00" stays 100 and never
	// becomes 10,000 yen. Text the new currency can't hold exactly keeps the stored value, shown.
	let rowsCurrency: string | null = null;
	$effect(() => {
		const cur = currency;
		untrack(() => {
			if (!inv?.lines || cur === rowsCurrency) return;
			rowsCurrency = cur;
			const read = (text: string) =>
				parseMoney(text, cur) ?? parseMoney(text.trim().replace(/[.,]0+$/, ""), cur);
			inv.lines.forEach((line, i) => {
				const row = rows[i];
				if (!row) return;
				if (line.rate != null) {
					const r = read(row.rate);
					if (r != null) line.rate = r;
					row.rate = moneyInput(line.rate ?? null, cur);
				}
				const a = read(row.amount);
				if (a != null) line.amount = a;
				row.amount = moneyInput(line.amount ?? 0, cur);
			});
		});
	});

	function rowOf(l: Line, cur: string | null | undefined): Row {
		return {
			qty: l.quantity != null ? String(l.quantity) : "",
			rate: moneyInput(l.rate ?? null, cur),
			amount: moneyInput(l.amount ?? 0, cur),
		};
	}

	let started = false;
	async function open() {
		error = "";
		try {
			show(await commands.loadInvoice(path));
			if (!started && start) {
				started = true;
				if (start === "pay") {
					// Its Payments section appears with the loaded invoice.
					await tick();
					payments?.ask();
				} else exportPdf();
			}
		} catch (e) {
			error = errorText(e);
		}
	}

	async function loadChoices() {
		const [c, t, s, b] = await Promise.allSettled([
			commands.listClients(),
			commands.loadTax(),
			commands.listServices(),
			commands.listBlocks(),
		]);
		if (c.status === "fulfilled")
			clients = c.value.filter((x) => !x.problem).map((x) => ({ value: x.slug, label: x.name }));
		if (t.status === "fulfilled")
			taxCodes = (t.value.file.codes ?? []).map((x) => ({
				value: x.id ?? "",
				label: x.label ?? x.id ?? "",
			}));
		if (s.status === "fulfilled")
			services = s.value.cards.map((x) => ({ value: x.slug, label: x.name }));
		if (b.status === "fulfilled")
			blocks = b.value
				.filter((x) => x.block)
				.map((x) => ({ value: x.slug, label: x.block?.title || x.slug }));
	}

	onMount(() => {
		open();
		loadChoices();
	});

	// What the invoice shows, worked out again as it's edited (and when the records change).
	let timer: ReturnType<typeof setTimeout> | undefined;
	$effect(() => {
		void recheck;
		if (!inv) return;
		const body = $state.snapshot(inv) as Invoice;
		clearTimeout(timer);
		timer = setTimeout(async () => {
			try {
				computed = await commands.previewInvoice(body);
			} catch (e) {
				error = errorText(e);
			}
		}, 120);
	});

	onMount(() =>
		onVaultChanged((paths) => {
			if (paths.some((p) => p === path || p.endsWith(`/${path}`))) {
				if (dirty) changed = true;
				else open();
			} else {
				recheck++;
				loadChoices();
			}
		}),
	);

	export async function save(): Promise<boolean> {
		if (!inv || locked) return false;
		busy = true;
		error = "";
		try {
			const r = await commands.saveInvoice(path, $state.snapshot(inv) as Invoice, revision);
			if (r.kind === "changed_on_disk") {
				changed = true;
				return false;
			}
			show(r.file as InvoiceFile);
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	/** Asks before sending, with the PDF it will send: after it the invoice can't change. */
	/** A payment came in: recorded on the invoice, which shows what is still owed. */
	async function pay(p: NewPayment): Promise<boolean> {
		busy = true;
		payError = "";
		try {
			const r = await commands.recordPayment(path, revision, p);
			if (r.kind === "changed_on_disk") {
				changed = true;
				return false;
			}
			show(r.file as InvoiceFile);
			return true;
		} catch (e) {
			payError = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	/** Can be cancelled or unlocked: sent (or numbered, for cancel), so nothing paid yet. */
	const correctable = $derived(!quote && ["sent", "issued"].includes(status) && credited === 0);
	async function correct() {
		const what = correcting;
		if (!what) return;
		busy = true;
		correctError = "";
		try {
			const r =
				what === "cancel"
					? await commands.cancelInvoice(path, revision, reason)
					: await commands.unlockInvoice(path, revision, reason);
			if (r.kind === "changed_on_disk") changed = true;
			else show(r.file as InvoiceFile);
			correcting = null;
			reason = "";
		} catch (e) {
			correctError = errorText(e);
		} finally {
			busy = false;
		}
	}

	/** What arrived for a payment in another currency, added or changed later (F043). */
	async function setReceived(index: number, amount: number | null): Promise<boolean> {
		busy = true;
		payError = "";
		try {
			const received = amount != null && receivedIn ? { amount, currency: receivedIn } : null;
			const r = await commands.setPaymentReceived(path, revision, index, received);
			if (r.kind === "changed_on_disk") {
				changed = true;
				return false;
			}
			show(r.file as InvoiceFile);
			return true;
		} catch (e) {
			payError = errorText(e);
			return false;
		} finally {
			busy = false;
		}
	}

	async function removePayment(index: number) {
		busy = true;
		payError = "";
		try {
			const r = await commands.removePayment(path, revision, index);
			if (r.kind === "changed_on_disk") changed = true;
			else show(r.file as InvoiceFile);
		} catch (e) {
			payError = errorText(e);
		} finally {
			busy = false;
		}
	}

	function askRemind() {
		remindError = "";
		remindOpen = true;
		loadPages();
	}

	/** Sends the reminder (`how`: by email, prepared in the mail app, or sent myself). */
	async function remind(how: "email" | "prepare" | "myself", message?: Message) {
		busy = true;
		remindError = "";
		const m = message ?? { to: [], cc: [], bcc: [], subject: "", body: "" };
		try {
			let copyProblem: string | null = null;
			if (how === "email") {
				const sent = await commands.sendReminder(path, m);
				show(sent.file as InvoiceFile);
				copyProblem = sent.copy_problem ?? null;
			} else {
				show((await commands.remindByHand(path, m, how === "prepare")) as InvoiceFile);
			}
			remindOpen = false;
			notice =
				how === "email"
					? `Reminder sent to ${m.to.join(", ")}.${copyProblem ? ` ${copyProblem}` : ""}`
					: "The reminder is kept in the invoice's history.";
		} catch (e) {
			remindError = errorText(e);
		} finally {
			busy = false;
		}
	}

	export function askSend() {
		sendError = "";
		confirmSend = true;
		loadPages();
	}

	/** The number the email was written with: the invoice's, or the one a draft will get. */
	const expected = $derived(inv?.number ?? computed?.number ?? null);

	/** Opens the number question; answering it goes on with `go`. */
	function ask(n: Need, go: (first: FirstNumber) => void) {
		need = n;
		resumeWith = go;
		if (n.kind === "first") {
			firstSeq = "1";
			firstFormat = n.formats[0]?.pattern ?? "";
			customPattern = "";
		}
	}

	/** Send email: numbered, PDF saved, emailed, marked sent; or why not, with the dialog open. */
	async function sendEmail(message: Message, first: FirstNumber | null = null) {
		if (!inv || locked) return;
		// Saving sets busy, which keeps the dialog's buttons off until it's done.
		if (dirty && !(await save())) return;
		busy = true;
		sendError = "";
		try {
			const r = await commands.sendInvoiceEmail(path, revision, first, expected, message);
			if (r.kind === "issued" || r.kind === "sent_no_copy") {
				need = null;
				confirmSend = false;
				show(r.file as InvoiceFile);
				onmoved(path);
				notice = `Emailed to ${message.to.join(", ")}. Its PDF is saved in ${savedPdf ?? "the vault"}`;
				// MAIL-18: sent; only its copy in Sent didn't save.
				if (r.kind === "sent_no_copy") notice += `. ${r.message}`;
			} else if (r.kind === "needs") {
				ask(r.need as Need, (f) => sendEmail(message, f));
			} else if (r.kind === "not_sent") {
				need = null;
				show(r.file as InvoiceFile);
				onmoved(path);
				sendError = r.message;
				// A number the email didn't have yet goes into the parts I didn't change.
				await sendDialog?.compose(false);
			} else if (r.kind === "problem") {
				need = null;
				sendError = r.message;
			} else if (r.kind === "changed_on_disk") {
				confirmSend = false;
				changed = true;
			}
		} catch (e) {
			sendError = errorText(e);
		} finally {
			busy = false;
		}
	}

	/** Prepare email (no account): numbered, PDF saved and shown, the mail app opened. */
	async function prepareEmail(message: Message, first: FirstNumber | null = null) {
		if (!inv || locked) return;
		// Saving sets busy, which keeps the dialog's buttons off until it's done.
		if (dirty && !(await save())) return;
		busy = true;
		sendError = "";
		try {
			const r = await commands.prepareInvoiceEmail(path, revision, first, expected, message);
			if (r.kind === "prepared") {
				need = null;
				confirmSend = false;
				show(r.file as InvoiceFile);
				onmoved(path);
				await navigator.clipboard?.writeText(message.body).catch(() => {});
				notice = `Its PDF is in ${r.pdf}, and your mail app has the message (it's copied too). Attach the PDF and send it, then press Send and I sent it myself.`;
			} else if (r.kind === "needs") {
				ask(r.need as Need, (f) => prepareEmail(message, f));
			} else if (r.kind === "not_sent") {
				need = null;
				show(r.file as InvoiceFile);
				onmoved(path);
				sendError = r.message;
				await sendDialog?.compose(false);
			} else if (r.kind === "problem") {
				need = null;
				sendError = r.message;
			} else if (r.kind === "changed_on_disk") {
				confirmSend = false;
				changed = true;
			}
		} catch (e) {
			sendError = errorText(e);
		} finally {
			busy = false;
		}
	}

	async function loadPages() {
		if (!inv) return;
		const made = $state.snapshot(inv) as Invoice;
		const key = JSON.stringify(made);
		pagesError = "";
		// Made from the same invoice a moment ago (its details and back): those pages, at once.
		const kept = cachedPdf(key);
		if (kept) return void (pages = kept);
		pages = null;
		try {
			pages = await commands.invoicePdfPages(made);
			keepPdf(key, pages);
		} catch (e) {
			pagesError = errorText(e);
		}
	}

	/** The invoice as its PDF, as it is in the editor now. */
	export function showPdf() {
		onpdf(true);
	}
	// Made each time it shows, from what the editor holds then (saved or not), unless the same
	// invoice was made a moment ago (pdfCache).
	let loaded = $derived(inv !== null);
	$effect(() => {
		if (pdf && loaded) untrack(loadPages);
	});
	const pdfTitle = $derived(
		(inv?.number ?? computed?.number)
			? `PDF of ${inv?.number ?? computed?.number}`
			: "PDF of this draft",
	);

	/** Saves the invoice's PDF into a folder the user picks; a file there is replaced only if asked. */
	export async function exportPdf() {
		if (!inv) return;
		if (dirty && !(await save())) return;
		error = "";
		try {
			const last = await commands.exportFolder();
			const folder = await pickFolder("Export the PDF to", last ?? undefined);
			if (folder) await writePdf(folder, false);
		} catch (e) {
			error = errorText(e);
		}
	}
	async function writePdf(folder: string, replace: boolean) {
		replaceFile = null;
		try {
			const r = await commands.exportInvoicePdf(path, folder, replace);
			if (r.kind === "exists") replaceFile = { file: r.file, folder };
			else notice = `Exported to ${r.file}`;
		} catch (e) {
			error = errorText(e);
		}
	}
	const savedPdf = $derived(
		[...(inv?.history ?? [])].reverse().find((h) => h.event === "pdf_saved")?.detail ?? null,
	);
	async function revealPdf() {
		try {
			await commands.revealInvoicePdf(path);
		} catch (e) {
			error = errorText(e);
		}
	}

	async function send(first: FirstNumber | null = null) {
		confirmSend = false;
		if (!inv || locked) return;
		if (dirty && !(await save())) return;
		busy = true;
		error = "";
		try {
			const r = await commands.sendInvoice(path, revision, first);
			if (r.kind === "issued") {
				need = null;
				show(r.file as InvoiceFile);
				onmoved(path);
				const at = [...((r.file as InvoiceFile).invoice.history ?? [])]
					.reverse()
					.find((h) => h.event === "pdf_saved")?.detail;
				if (at) notice = `Sent. Its PDF is saved in ${at}`;
			} else if (r.kind === "needs") {
				ask(r.need as Need, (f) => send(f));
			} else if (r.kind === "not_sent") {
				// Numbered and moved, but its PDF couldn't be saved: stay on it so Send can retry.
				show(r.file as InvoiceFile);
				onmoved(path);
				error = r.message;
			} else if (r.kind === "problem") {
				error = r.message;
			} else {
				changed = true;
			}
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	async function deleteDraft() {
		confirmDelete = false;
		try {
			await commands.deleteInvoiceDraft(path);
			snapshot = JSON.stringify(inv);
			onback();
		} catch (e) {
			error = errorText(e);
		}
	}

	const firstPattern = $derived(firstFormat === "custom" ? customPattern.trim() : firstFormat);
	const firstNumber = $derived.by((): FirstNumber | null => {
		if (need?.kind !== "first") return null;
		const seq = Number(firstSeq);
		if (!Number.isInteger(seq) || seq < 1 || !firstPattern) return null;
		const known = need.formats.find((f) => f.pattern === firstPattern);
		return { seq, pattern: firstPattern, seq_padding: known ? (known.seq_padding ?? null) : 2 };
	});

	// Lines.
	function addLine() {
		if (!inv) return;
		inv.lines = [...(inv.lines ?? []), { description: "", amount: 0 } as Line];
		openAsShown(inv.lines);
		rows = [...rows, { qty: "", rate: "", amount: "" }];
	}
	async function lineFromService(slug: string) {
		if (!inv || !slug) return;
		try {
			const line = await commands.invoiceLineFromService(
				slug,
				inv.client ?? null,
				inv.period ?? null,
				currency,
			);
			inv.lines = [...(inv.lines ?? []), line as Line];
			openAsShown(inv.lines);
			rows = [...rows, rowOf(line as Line, currency)];
		} catch (e) {
			error = errorText(e);
		}
		addService = "";
	}
	function removeLine(i: number) {
		if (!inv) return;
		inv.lines = (inv.lines ?? []).filter((_, j) => j !== i);
		rows = rows.filter((_, j) => j !== i);
		opened = Object.fromEntries(
			Object.entries(opened)
				.filter(([j]) => Number(j) !== i)
				.map(([j, v]) => [Number(j) > i ? Number(j) - 1 : Number(j), v]),
		);
	}
	function setQty(i: number, text: string) {
		rows[i].qty = text;
		const q = parseQuantity(text);
		if (inv?.lines && q !== undefined) inv.lines[i].quantity = q;
	}
	function setRate(i: number, text: string) {
		rows[i].rate = text;
		const r = parseMoney(text, currency);
		if (inv?.lines && r !== undefined) inv.lines[i].rate = r;
	}
	function setAmount(i: number, text: string) {
		rows[i].amount = text;
		const a = parseMoney(text, currency);
		if (inv?.lines && a !== undefined) inv.lines[i].amount = a ?? 0;
	}
	const multiplied = (l: Line) => l.quantity != null && l.rate != null;

	// Short lines: description and amount. A line opens whole when it's shown with more than
	// that (a quantity other than 1, its own tax); after that only I open or close it, so typing
	// never folds a line under my cursor. A unit with quantity 1 (a service's "week") changes
	// nothing in the amount: it stays, folded. A sent invoice shows all of every line.
	let opened = $state<Record<number, boolean>>({});
	const short = (l: Line) => (l.quantity == null || l.quantity === 1) && !l.tax?.code;
	/** Sets how each line not seen yet opens. */
	function openAsShown(lines: Line[]) {
		lines.forEach((l, i) => (opened[i] ??= !short(l)));
	}
	const whole = (i: number) => locked || (opened[i] ?? false);
	/** In a short line with quantity 1 and a rate, the amount typed is the rate. */
	const rateIsAmount = (l: Line) => multiplied(l) && l.quantity === 1;
	/** The rate typed as a short line's amount: cleared, it's 0 until retyped, never gone. */
	function setShortRate(i: number, text: string) {
		rows[i].rate = text;
		const r = parseMoney(text, currency);
		if (inv?.lines && r !== undefined) inv.lines[i].rate = r ?? 0;
	}

	// Everything but client, lines and totals: under More, open or closed as I left it.
	const MORE_KEY = "invoice.more";
	let moreOpen = $state(readMore());
	function readMore() {
		try {
			return localStorage.getItem(MORE_KEY) === "open";
		} catch {
			return false;
		}
	}
	function toggleMore() {
		moreOpen = !moreOpen;
		try {
			localStorage.setItem(MORE_KEY, moreOpen ? "open" : "closed");
		} catch {
			// Not remembered; it still opens.
		}
	}
	// A sent invoice can't change: all of it shows.
	const showMore = $derived(moreOpen || locked);
	/** What More holds that's set, so a closed More still says it. */
	const moreSummary = $derived.by(() => {
		if (!inv) return "";
		const parts: string[] = [];
		if (inv.issue_date) parts.push(`Issued ${formatDate(inv.issue_date)}`);
		const due = (quote ? inv.valid_until : inv.due_date) ?? computed?.due_date;
		if (due) parts.push(`${quote ? "Valid until" : "Due"} ${formatDate(due)}`);
		if (inv.period?.start && inv.period?.end)
			parts.push(rangeText(inv.period.start, inv.period.end));
		if (inv.currency) parts.push(inv.currency);
		if (inv.tax) parts.push(`${taxLabel(inv.tax)} for every line`);
		if (inv.mode) parts.push(inv.mode === "simple" ? "Simple layout" : "Detailed layout");
		const n = chosen.length + own.length;
		if (n) parts.push(n === 1 ? "1 block" : `${n} blocks`);
		if (inv.notes?.trim()) parts.push("Notes");
		return parts.join(", ");
	});
	const shownAmount = (i: number) => computed?.lines?.[i]?.amount ?? inv?.lines?.[i]?.amount ?? 0;
	const taxLabel = (code: string | undefined) =>
		taxCodes.find((t) => t.value === code)?.label ?? code ?? "none";
	const taxItems = (i: number) => {
		const auto = computed?.lines?.[i]?.tax?.code;
		return [{ value: "", label: `Automatic (${taxLabel(auto)})` }, ...taxCodes];
	};
	function setTax(i: number, code: string) {
		if (!inv?.lines) return;
		// Keys the app doesn't edit stay (decision 0013); the category and rate follow the code.
		const kept = inv.lines[i].tax;
		inv.lines[i].tax = code
			? { ...kept, code, category: undefined, rate_bp: undefined }
			: undefined;
	}

	// Blocks: on a draft, the chosen ones follow the records; text written here is the invoice's own.
	const own = $derived(
		(inv?.blocks ?? []).map((b, i) => ({ b, i })).filter(({ b }) => (draft ? !b.slug : true)),
	);
	const chosen = $derived(draft ? (computed?.blocks ?? []).filter((b) => b.slug) : []);
	const blockItems = $derived(blocks.filter((b) => !chosen.some((c) => c.slug === b.value)));
	const blockTitle = (slug: string) => blocks.find((b) => b.value === slug)?.label ?? slug;
	function leaveOut(slug: string) {
		if (!inv) return;
		inv.add_blocks = (inv.add_blocks ?? []).filter((s) => s !== slug);
		if (!(inv.exclude_blocks ?? []).includes(slug))
			inv.exclude_blocks = [...(inv.exclude_blocks ?? []), slug];
	}
	function takeBack(slug: string) {
		if (!inv) return;
		inv.exclude_blocks = (inv.exclude_blocks ?? []).filter((s) => s !== slug);
	}
	function blockAdded(slug: string) {
		if (!inv || !slug) return;
		if ((inv.exclude_blocks ?? []).includes(slug)) takeBack(slug);
		else inv.add_blocks = [...(inv.add_blocks ?? []), slug];
		addBlock = "";
	}
	function addText() {
		if (!inv) return;
		inv.blocks = [...(inv.blocks ?? []), { text: "" }];
	}
	function removeBlock(i: number) {
		if (!inv) return;
		inv.blocks = (inv.blocks ?? []).filter((_, j) => j !== i);
	}

	// Optional text fields: empty means "not set".
	const field = (
		key: "issue_date" | "supply_date" | "due_date" | "valid_until" | "notes" | "currency",
	) => ({
		get: () => (inv?.[key] as string | undefined) ?? "",
		set: (v: string) => {
			if (inv) inv[key] = v.trim() ? v : undefined;
		},
	});
	const issueF = field("issue_date");
	const supplyF = field("supply_date");
	const dueF = field("due_date");
	const validF = field("valid_until");
	const notesF = field("notes");
	const currencyF = field("currency");
	const periodF = (end: "start" | "end") => ({
		get: () => inv?.period?.[end] ?? "",
		set: (v: string) => {
			if (!inv) return;
			const p = { start: inv.period?.start ?? "", end: inv.period?.end ?? "", [end]: v };
			inv.period = p.start || p.end ? p : undefined;
		},
	});
	const startF = periodF("start");
	const endF = periodF("end");

	function onkeydown(e: KeyboardEvent) {
		if (e.metaKey && !e.ctrlKey && e.key.toLowerCase() === "s") {
			e.preventDefault();
			save();
		}
	}
</script>

<svelte:window {onkeydown} />

{#snippet sectionHead(id: string, text: string, hint?: string)}
	<div class="flex flex-col gap-1">
		<h3 {id} class="text-base font-semibold">{text}</h3>
		{#if hint}<p class="text-sm text-muted-foreground">{hint}</p>{/if}
	</div>
{/snippet}

<!-- What just happened (a file saved, a failure): shown with the PDF too, as Export is there. -->
{#snippet said()}
	{#if error}
		<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
			{error}
		</p>
	{/if}
	{#if notice}
		<div
			role="status"
			aria-label="Done"
			class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
		>
			<p class="min-w-0 flex-1 break-words">{notice}</p>
			<Button variant="secondary" onclick={() => (notice = "")}>OK</Button>
		</div>
	{/if}
{/snippet}

{#snippet party(label: string, p: Computed["from"] | undefined, payment: boolean)}
	<div
		class="flex flex-col gap-1 rounded-field border border-border p-4 text-sm"
		aria-label={label}
		role="group"
	>
		<p class="text-xs text-muted-foreground">{label}</p>
		{#if p?.name}
			<p class="font-medium">{p.name}</p>
			{#each p.address ?? [] as line, i (i)}<p>{line}</p>{/each}
			{#each p.ids ?? [] as id, i (i)}<p class="text-muted-foreground">
					{id.label}: {id.value}
				</p>{/each}
			{#if payment}
				{#each p.payment ?? [] as f, i (i)}<p class="text-muted-foreground">
						{f.label}: {f.value}
					</p>{/each}
			{/if}
		{:else}
			<p class="text-muted-foreground">Not chosen yet</p>
		{/if}
	</div>
{/snippet}

{#if pdf && !pages && !pagesError}
	<!-- One spinner from the moment the PDF opens until its pages are there, while the invoice is
	     read and then while its pages are made, so it never starts over. -->
	<Loading now label="Generating PDF" />
{/if}
{#if pdf && inv}
	<!-- The PDF on its own: the pages as big as the pane allows, no frame around them. Its title
	     and zoom stay at the top of the pane as the pages scroll under them; the bar reaches over
	     the pane's padding, so nothing shows above it. -->
	<section class="flex flex-col gap-4" aria-label={pdfTitle}>
		<div
			class="sticky -top-content z-10 -mx-content -mt-content flex flex-wrap items-center gap-3 bg-(--pane) px-content pt-content pb-3"
		>
			<h2 class="min-w-0 flex-1 text-xl font-semibold">{pdfTitle}</h2>
			<span
				aria-label="Zoom level"
				class="min-w-12 text-right text-sm text-muted-foreground tabular-nums"
			>
				{Math.round(zoom * 100)}%
			</span>
			<ButtonGroup label="Zoom">
				<Button
					icon
					variant="tertiary"
					aria-label="Zoom out"
					disabled={zoom <= ZOOM_MIN}
					onclick={() => (zoom = stepZoom(zoom, -1))}
				>
					<Minus />
				</Button>
				<Button
					icon
					variant="tertiary"
					aria-label="Fit to width"
					title="Fit to width"
					onclick={() => (zoom = 1)}
				>
					<MoveHorizontal />
				</Button>
				<Button
					icon
					variant="tertiary"
					aria-label="Zoom in"
					disabled={zoom >= ZOOM_MAX}
					onclick={() => (zoom = stepZoom(zoom, 1))}
				>
					<Plus />
				</Button>
			</ButtonGroup>
		</div>
		{#if draft}
			<p class="text-sm text-muted-foreground">
				As it will print. {computed?.number
					? `It gets ${computed.number} when you send it.`
					: "It gets its number when you send it."}
			</p>
		{:else if savedPdf}
			<p class="flex flex-wrap items-center gap-x-3 text-sm text-muted-foreground">
				Saved in {savedPdf} when it was sent.
				<Button variant="tertiary" class="-my-2" onclick={revealPdf}>Show the saved PDF</Button>
			</p>
		{/if}
		{@render said()}
		<PdfPages {pages} error={pagesError} fill bind:zoom />
	</section>
{/if}

<!-- Hidden, not gone, while the PDF shows: its edits are kept for when it comes back. -->
<div hidden={pdf}>
	<div class="flex flex-col gap-8">
		<div class="flex items-center gap-3">
			<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">{title}</h2>
			<span
				class="rounded-full border border-border px-2 py-0.5 text-xs text-muted-foreground"
				role="status"
				aria-label="Status"
			>
				{statusLabel(status, overdue)}
			</span>
		</div>

		{#if creditNote && inv?.credits}
			<p class="-mt-4 text-sm text-muted-foreground">Corrects {inv.credits}</p>
		{/if}
		{#if inv?.quote}
			<p class="-mt-4 text-sm text-muted-foreground">From quote {inv.quote}</p>
		{/if}

		{#if changed}
			<div
				role="alert"
				class="flex flex-wrap items-center gap-3 rounded-md border border-border bg-muted p-3 text-sm"
			>
				<p class="min-w-0 flex-1">This {noun} changed outside the app. Your edits aren't saved.</p>
				<Button variant="secondary" onclick={() => (changed = false)}>Keep editing</Button>
				<Button variant="secondary" onclick={open}>Load the new version</Button>
			</div>
		{/if}
		{@render said()}
		{#if locked}
			<p role="status" class="text-sm text-muted-foreground">
				{status === "cancelled"
					? "Cancelled, so it can't be changed. It keeps its number."
					: quote
						? "Sent, so it can't be changed. Make an invoice from it once it's accepted."
						: correctable
							? "Sent, so it can't be changed. To fix it, unlock it at the bottom of the page."
							: "Sent, so it can't be changed. Corrections come with credit notes."}
			</p>
		{/if}
		{#if inv && !creditNote && !quote && ["sent", "partially_paid", "paid"].includes(status)}
			<Payments
				bind:this={payments}
				payments={inv.payments ?? []}
				{owed}
				{currency}
				{receivedIn}
				{busy}
				error={payError}
				onpay={pay}
				onremove={removePayment}
				onreceived={setReceived}
				onproof={(path) => commands.revealProof(path).catch((e) => (payError = errorText(e)))}
			/>
		{/if}
		{#if inv && !creditNote && !quote && ["sent", "partially_paid"].includes(status) && owed > 0}
			<div class="flex flex-wrap items-center gap-3">
				<Button variant="secondary" disabled={busy} onclick={askRemind}>Send a reminder</Button>
				{#if reminders > 0}
					<span class="text-sm text-muted-foreground">
						{reminders === 1 ? "1 reminder sent" : `${reminders} reminders sent`}
					</span>
				{/if}
			</div>
		{/if}
		{#if computed?.warnings?.length}
			<ul
				role="status"
				aria-label="Check before sending"
				class="flex flex-col gap-1 rounded-md border border-border bg-muted p-3 text-sm"
			>
				{#each computed.warnings as w, i (i)}<li>{w}</li>{/each}
			</ul>
		{/if}

		{#if !inv}
			<Loading />
		{:else}
			<div class="grid gap-4 sm:max-w-md">
				<Select
					label="Client"
					items={clients}
					bind:value={() => inv?.client ?? "", (v) => inv && (inv.client = v || undefined)}
					placeholder="Choose a client"
					disabled={!draft}
				/>
			</div>

			<section aria-labelledby="inv-lines" class="flex flex-col gap-4">
				{@render sectionHead(
					"inv-lines",
					"Lines",
					"An amount, or a quantity times a rate. Each line has its tax.",
				)}
				<ul class="flex flex-col gap-3" aria-label="Lines">
					{#each inv.lines ?? [] as line, i (i)}
						<li
							class="flex flex-col gap-3 rounded-field border border-border p-4"
							aria-label="Line {i + 1}"
						>
							<div class="flex items-start gap-3">
								<div class="min-w-0 flex-1">
									<Textarea
										aria-label="Description of line {i + 1}"
										rows={1}
										bind:value={line.description}
										disabled={locked}
									/>
								</div>
								{#if !whole(i)}
									<div class="w-36 shrink-0">
										{#if !multiplied(line)}
											<Input
												aria-label="Amount of line {i + 1}"
												placeholder="Amount"
												value={rows[i]?.amount}
												oninput={(e) => setAmount(i, e.currentTarget.value)}
												disabled={locked}
											/>
										{:else if rateIsAmount(line)}
											<Input
												aria-label="Amount of line {i + 1}"
												placeholder="Amount"
												value={rows[i]?.rate}
												oninput={(e) => setShortRate(i, e.currentTarget.value)}
												disabled={locked}
											/>
										{:else}
											<Input
												aria-label="Amount of line {i + 1}"
												value={formatMoney(shownAmount(i), null)}
												disabled
											/>
										{/if}
									</div>
								{/if}
								<Button
									icon
									variant="tertiary"
									aria-label="Quantity, rate and tax of line {i + 1}"
									aria-expanded={whole(i)}
									title={whole(i) ? "Show only the amount" : "Quantity, rate and tax"}
									onclick={() => (opened[i] = !whole(i))}
								>
									<SlidersHorizontal />
								</Button>
								{#if !locked}
									<Button
										icon
										variant="danger"
										aria-label="Remove line {i + 1}"
										onclick={() => removeLine(i)}
									>
										<X />
									</Button>
								{/if}
							</div>
							{#if whole(i)}
								<!-- Placeholders go once a field is filled: these name the columns. -->
								<div
									aria-hidden="true"
									class="-mb-2 hidden gap-3 px-1 text-xs text-muted-foreground sm:grid {LINE_GRID}"
								>
									<span>Qty</span><span>Unit</span><span>Rate</span><span>Amount</span><span>
										Tax
									</span>
								</div>
								<div class="grid gap-3 {LINE_GRID}">
									<Input
										aria-label="Quantity of line {i + 1}"
										placeholder="Qty"
										value={rows[i]?.qty}
										oninput={(e) => setQty(i, e.currentTarget.value)}
										disabled={locked}
									/>
									<Input
										aria-label="Unit of line {i + 1}"
										placeholder="Unit"
										bind:value={
											() => line.unit ?? "", (v) => (line.unit = v.trim() ? v : undefined)
										}
										disabled={locked}
									/>
									<Input
										aria-label="Rate of line {i + 1}"
										placeholder="Rate"
										value={rows[i]?.rate}
										oninput={(e) => setRate(i, e.currentTarget.value)}
										disabled={locked}
									/>
									{#if multiplied(line)}
										<Input
											aria-label="Amount of line {i + 1}"
											value={formatMoney(shownAmount(i), null)}
											disabled
										/>
									{:else}
										<Input
											aria-label="Amount of line {i + 1}"
											placeholder="Amount"
											value={rows[i]?.amount}
											oninput={(e) => setAmount(i, e.currentTarget.value)}
											disabled={locked}
										/>
									{/if}
									<Select
										aria-label="Tax of line {i + 1}"
										items={taxItems(i)}
										value={line.tax?.code ?? ""}
										onchange={(v) => setTax(i, v)}
										disabled={locked}
									/>
								</div>
							{/if}
						</li>
					{/each}
				</ul>
				{#if !locked}
					<div class="flex flex-wrap items-end gap-3">
						<Button variant="secondary" onclick={addLine}><Plus /> Add line</Button>
						{#if services.length}
							<Select
								class="w-72"
								aria-label="Add from a service"
								items={services}
								bind:value={addService}
								placeholder="Add from a service"
								onchange={lineFromService}
							/>
						{/if}
					</div>
				{/if}
			</section>

			<section aria-labelledby="inv-totals" class="flex flex-col gap-3">
				{@render sectionHead("inv-totals", "Totals")}
				<dl class="grid max-w-md grid-cols-[1fr_auto] gap-x-6 gap-y-1 text-sm">
					<dt class="text-muted-foreground">Subtotal</dt>
					<dd class="text-right tabular-nums">
						{formatMoney(computed?.totals?.subtotal ?? 0, currency)}
					</dd>
					{#each computed?.tax_summary ?? [] as t, i (i)}
						<dt class="text-muted-foreground">
							{t.rate_bp ? `VAT ${percent(t.rate_bp)}` : `No VAT (${t.category})`} on {formatMoney(
								t.base ?? 0,
								currency,
							)}
						</dt>
						<dd class="text-right tabular-nums">{formatMoney(t.tax ?? 0, currency)}</dd>
					{/each}
					<dt class="font-semibold">Total</dt>
					<dd class="text-right font-semibold tabular-nums" aria-label="Total">
						{formatMoney(computed?.totals?.total ?? 0, currency)}
					</dd>
				</dl>
				{#each (computed?.tax_summary ?? []).filter((t) => t.note) as t, i (i)}
					<p class="max-w-2xl text-sm whitespace-pre-line text-muted-foreground">{t.note}</p>
				{/each}
			</section>

			{#if !locked}
				<div class="flex flex-wrap items-center gap-x-3 gap-y-1">
					<Button
						variant="secondary"
						aria-expanded={moreOpen}
						aria-controls="inv-more"
						aria-describedby={moreSummary && !moreOpen ? "inv-more-summary" : undefined}
						onclick={toggleMore}
					>
						<ChevronDown class="transition-transform {moreOpen ? 'rotate-180' : ''}" />
						{moreOpen ? "Less" : "More: dates, currency, layout, blocks, notes"}
					</Button>
					{#if moreSummary && !moreOpen}
						<p id="inv-more-summary" class="text-sm text-muted-foreground">{moreSummary}</p>
					{/if}
				</div>
			{/if}
			<div id="inv-more" class="contents">
				{#if showMore}
					<div class="flex flex-col gap-8">
						<section aria-labelledby="inv-details" class="flex flex-col gap-4">
							{@render sectionHead("inv-details", "Dates and layout")}
							<div class="grid gap-4 sm:grid-cols-2">
								<Combobox
									label="Currency"
									items={currencyItems()}
									bind:value={currencyF.get, currencyF.set}
									placeholder={currency ? `${currency} (the client's)` : "Choose"}
									disabled={!draft}
								/>
								<Select
									label="Tax for this invoice"
									items={[{ value: "", label: "Automatic, line by line" }, ...taxCodes]}
									value={inv.tax ?? ""}
									onchange={(v) => (inv!.tax = v || undefined)}
									disabled={!draft}
									description={draft
										? "Every line gets it, except a line with its own."
										: "Numbered: each line keeps its tax, and can be changed line by line."}
								/>
								<Input
									label="Issue date"
									type="date"
									bind:value={issueF.get, issueF.set}
									disabled={!draft}
									placeholder="The day you send it"
								/>
								{#if quote}
									<Input
										label="Valid until"
										type="date"
										bind:value={validF.get, validF.set}
										disabled={locked}
										placeholder={computed?.due_date
											? `${formatDate(computed.due_date)}, 30 days on`
											: "30 days after the issue date"}
										description={draft && !inv.valid_until
											? "Empty: 30 days after the issue date."
											: undefined}
									/>
								{:else}
									<Input
										label="Due date"
										type="date"
										bind:value={dueF.get, dueF.set}
										disabled={locked}
										placeholder={computed?.due_date
											? `${formatDate(computed.due_date)}, from the terms`
											: "From the terms"}
										description={draft && !inv.due_date
											? "Empty: the payment terms, counted from the issue day."
											: undefined}
									/>
								{/if}
								<Input
									label="Period from"
									type="date"
									bind:value={startF.get, startF.set}
									disabled={locked}
								/>
								<Input
									label="Period to"
									type="date"
									bind:value={endF.get, endF.set}
									disabled={locked}
								/>
								<Input
									label="Date of supply"
									type="date"
									bind:value={supplyF.get, supplyF.set}
									disabled={locked}
									placeholder={computed?.supply_date ? formatDate(computed.supply_date) : undefined}
									description={!inv.supply_date
										? "Empty: the period's end, else the issue date."
										: undefined}
								/>
								<Select
									label="PDF layout"
									items={[
										{ value: "simple", label: "Simple: description and amount" },
										{ value: "detailed", label: "Detailed: quantity, rate and tax" },
									]}
									bind:value={() => inv?.mode ?? "", (v) => inv && (inv.mode = v || undefined)}
									placeholder="As set for the client"
									disabled={locked}
								/>
							</div>
							<div class="grid gap-4 sm:grid-cols-2">
								{@render party("From", computed?.from, true)}
								{@render party("To", computed?.to, false)}
							</div>
						</section>

						<section aria-labelledby="inv-blocks" class="flex flex-col gap-4">
							{@render sectionHead(
								"inv-blocks",
								"Blocks",
								draft
									? "Chosen for this client; leave one out, add another, or write text for this invoice only."
									: locked
										? "As they print."
										: "As they will print; you can still fix the text.",
							)}
							{#if chosen.length}
								<ul class="flex flex-col gap-2" aria-label="Blocks on this invoice">
									{#each chosen as b (b.slug)}
										<li
											class="flex items-start gap-3 rounded-field border border-border p-4 text-sm"
										>
											<div class="min-w-0 flex-1">
												{#if b.heading}<p class="font-medium">{b.heading}</p>{/if}
												{#if b.text}<p class="whitespace-pre-line">{b.text}</p>{/if}
												{#each b.fields ?? [] as f, i (i)}<p class="text-muted-foreground">
														{f.label}: {f.value}
													</p>{/each}
											</div>
											<Button variant="tertiary" onclick={() => leaveOut(b.slug ?? "")}>
												Leave out
											</Button>
										</li>
									{/each}
								</ul>
							{/if}
							{#if draft && inv.exclude_blocks?.length}
								<ul class="flex flex-col gap-1 text-sm" aria-label="Left out">
									{#each inv.exclude_blocks as slug (slug)}
										<li class="flex items-center gap-3">
											<span class="text-muted-foreground">Left out: {blockTitle(slug)}</span>
											<Button variant="tertiary" onclick={() => takeBack(slug)}>Put back</Button>
										</li>
									{/each}
								</ul>
							{/if}
							{#each own as { b, i } (i)}
								<div class="flex items-start gap-3">
									<Textarea
										class="flex-1"
										aria-label={b.slug
											? `Text of ${blockTitle(b.slug)}`
											: `Text for this invoice ${i + 1}`}
										bind:value={() => b.text ?? "", (v) => (b.text = v)}
										disabled={locked}
									/>
									{#if !locked}
										<Button
											icon
											variant="danger"
											aria-label="Remove block {i + 1}"
											onclick={() => removeBlock(i)}
										>
											<X />
										</Button>
									{/if}
								</div>
							{/each}
							{#if !locked}
								<div class="flex flex-wrap items-end gap-3">
									<Button variant="secondary" onclick={addText}><Plus /> Add text</Button>
									{#if draft && blockItems.length}
										<Select
											class="w-72"
											aria-label="Add a block"
											items={blockItems}
											bind:value={addBlock}
											placeholder="Add a block"
											onchange={blockAdded}
										/>
									{/if}
								</div>
							{/if}
						</section>

						<section aria-labelledby="inv-notes" class="flex flex-col gap-4">
							{@render sectionHead("inv-notes", "Notes", "Printed after the lines and blocks.")}
							<Textarea aria-label="Notes" bind:value={notesF.get, notesF.set} disabled={locked} />
						</section>
					</div>
				{/if}
			</div>

			{#if draft}
				<div>
					<Button variant="danger" onclick={() => (confirmDelete = true)}>Delete draft</Button>
				</div>
			{:else if quote}
				<div class="flex flex-wrap gap-3">
					{#if status === "sent" || status === "declined"}
						<Button variant="secondary" disabled={busy} onclick={() => answer(true)}>
							Mark accepted
						</Button>
					{/if}
					{#if status === "sent" || status === "accepted"}
						<Button variant="secondary" disabled={busy} onclick={() => answer(false)}>
							Mark declined
						</Button>
					{/if}
				</div>
			{:else if correctable || creditable}
				<div class="flex flex-wrap gap-3">
					{#if status === "sent" && correctable}
						<Button variant="secondary" onclick={() => (correcting = "unlock")}>
							Unlock to fix it
						</Button>
					{/if}
					{#if creditable}
						<Button variant="secondary" disabled={busy} onclick={makeCreditNote}>
							Make a credit note
						</Button>
					{/if}
					{#if correctable}
						<Button variant="danger" onclick={() => (correcting = "cancel")}>
							{creditNote ? "Cancel credit note" : "Cancel invoice"}
						</Button>
					{/if}
				</div>
				{#if !correctable}
					<p class="text-sm text-muted-foreground">
						{credited > 0
							? "A credit note corrects it: to cancel or change it, cancel the credit note first."
							: "To cancel or change it, remove the payment first, or correct it with a credit note."}
					</p>
				{/if}
			{/if}
		{/if}
	</div>
</div>

<Dialog
	open={need !== null}
	title={need?.kind === "first"
		? `First ${need.prefix ? `${need.prefix} ` : ""}invoice of ${need.year}`
		: need?.kind === "prefix"
			? `${need.client} needs a prefix`
			: need?.kind === "earlier"
				? `Dated before ${need.number}`
				: need?.kind === "taken"
					? `${need.number} exists already`
					: ""}
	description={need?.kind === "first"
		? "No invoice of this series in the vault yet. Where does it start, and how does the number read? Continue a series you started elsewhere by giving its next number."
		: need?.kind === "prefix"
			? `Your company numbers invoices per client, so ${need.client} needs a prefix of 2 to 4 letters: Clients → ${need.client} → Their own invoice numbers.`
			: need?.kind === "earlier"
				? `${need.number} is dated ${formatDate(need.date)}. Numbers follow issue dates, so date this invoice then or later.`
				: need?.kind === "taken"
					? "Another invoice has this number. Check the series' invoices in the vault."
					: undefined}
	dismiss={need?.kind === "first" ? "Cancel" : "Close"}
	onclose={() => (need = null)}
>
	{#if need?.kind === "first"}
		<div class="flex flex-col gap-4">
			{#if need.problem}
				<p role="alert" class="text-sm text-destructive">{need.problem}</p>
			{/if}
			<Input label="Its number in the series" type="number" min="1" bind:value={firstSeq} />
			<Select
				label="The number reads like"
				description="Shown for the first number; yours goes in its place."
				items={[
					...need.formats.map((f) => ({ value: f.pattern, label: f.example })),
					{ value: "custom", label: "My own pattern" },
				]}
				bind:value={firstFormat}
			/>
			{#if firstFormat === "custom"}
				<Input
					label="Pattern"
					bind:value={customPattern}
					placeholders={placeholders.items}
					placeholder={"{{prefix}}-{{seq}}/{{year}}"}
					description="Placeholders: {'{{prefix}}'}, {'{{seq}}'}, {'{{year}}'}, {'{{yy}}'}."
				/>
			{/if}
		</div>
	{/if}
	{#snippet footer()}
		{#if need?.kind === "first"}
			<Button
				disabled={!firstNumber || busy}
				onclick={() => firstNumber && (resumeWith ?? send)(firstNumber)}
			>
				Send
			</Button>
		{/if}
	{/snippet}
</Dialog>

<SendDialog
	bind:this={sendDialog}
	bind:open={confirmSend}
	invoice={inv}
	title={expected ? `Send ${expected}` : `Send this ${noun}`}
	description={quote
		? `${draft ? "It gets its number and its" : "Its"} PDF is saved with your quotes, and it can't be changed after this.`
		: `${draft ? "It gets its number and its" : "Its"} PDF is saved with your invoices, and it can't be changed after this; corrections come with credit notes.`}
	{pages}
	{pagesError}
	{busy}
	error={sendError}
	onemail={(m) => sendEmail(m)}
	onprepare={(m) => prepareEmail(m)}
	onmyself={() => send()}
/>

<SendDialog
	bind:open={remindOpen}
	invoice={inv}
	reminder={path}
	title={`Remind about ${inv?.number ?? "this invoice"}`}
	description="Its PDF goes with it again, and the reminder is kept in the invoice's history."
	{pages}
	{pagesError}
	{busy}
	error={remindError}
	onemail={(m) => remind("email", m)}
	onprepare={(m) => remind("prepare", m)}
	onmyself={() => remind("myself")}
/>

<Dialog
	open={replaceFile !== null}
	title="Replace the file?"
	description={replaceFile ? `${replaceFile.file} is there already.` : undefined}
	onclose={() => (replaceFile = null)}
>
	{#snippet footer()}
		<Button onclick={() => replaceFile && writePdf(replaceFile.folder, true)}>Replace</Button>
	{/snippet}
</Dialog>

<Dialog
	open={correcting !== null}
	title={correcting === "cancel"
		? `Cancel ${inv?.number ?? "this invoice"}?`
		: `Unlock ${inv?.number ?? "this invoice"}?`}
	description={correcting === "cancel"
		? creditNote
			? `It keeps its number and file, shows as Cancelled, and no longer lowers what is outstanding on ${inv?.credits ?? "its invoice"}. This can't be undone.`
			: "It keeps its number and file, shows as Cancelled, and nothing is outstanding on it. This can't be undone."
		: creditNote
			? `It becomes Not sent, so it no longer lowers what is outstanding on ${inv?.credits ?? "its invoice"} until it's sent again with the same number.`
			: "It becomes Not sent: you can fix its lines, dates and notes, then send it again with the same number. Its number, client and company stay."}
	dismiss={correcting === "cancel" ? "Keep it" : undefined}
	onclose={() => {
		correcting = null;
		reason = "";
		correctError = "";
	}}
>
	<Textarea
		label="Why"
		placeholder={correcting === "cancel" ? "Sent to the wrong client" : "Wrong hours"}
		bind:value={reason}
		description="Kept in the invoice's history."
	/>
	{#if correctError}
		<p role="alert" class="text-sm text-destructive">{correctError}</p>
	{/if}
	{#snippet footer()}
		{#if correcting === "cancel"}
			<Button variant="danger" disabled={busy} onclick={correct}>
				{creditNote ? "Cancel credit note" : "Cancel invoice"}
			</Button>
		{:else}
			<Button disabled={busy || !reason.trim()} onclick={correct}>Unlock</Button>
		{/if}
	{/snippet}
</Dialog>

<Dialog
	bind:open={confirmDelete}
	title="Delete this draft?"
	description="It goes to the vault's trash."
>
	{#snippet footer()}
		<Button variant="danger" onclick={deleteDraft}>Delete draft</Button>
	{/snippet}
</Dialog>
