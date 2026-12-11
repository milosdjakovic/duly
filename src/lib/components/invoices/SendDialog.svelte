<!--
  SendDialog: Send for one invoice (decisions 0023, 0025). Email, its preview and the PDF in tabs.
  The email comes filled in from its template (Rust) and every part can be changed. With an
  account: "Send email" or "I sent it myself"; without: "Prepare email" or "I sent it myself".
  The editor does the sending; this only shows and collects. With `reminder` (the invoice's path) it
  is a reminder (F016): filled in from reminder-1 or reminder-2, and "Send reminder".
-->
<script lang="ts">
	import { commands, errorText, type Invoice } from "$lib/api";
	import { Button, Dialog, Input, TagInput, Textarea } from "$lib/ui";
	import PdfPages from "./PdfPages.svelte";

	export type Message = {
		to: string[];
		cc: string[];
		bcc: string[];
		subject: string;
		body: string;
	};
	type Email = Awaited<ReturnType<typeof commands.invoiceEmail>>;

	let {
		open = $bindable(false),
		invoice,
		title,
		description,
		pages,
		pagesError,
		busy = false,
		error = "",
		reminder = null,
		onemail,
		onprepare,
		onmyself,
	}: {
		open?: boolean;
		invoice: Invoice | null;
		title: string;
		description: string;
		pages: string[] | null;
		pagesError: string;
		busy?: boolean;
		error?: string;
		/** The sent invoice's path: a reminder about it instead of the invoice's email. */
		reminder?: string | null;
		onemail: (m: Message) => void;
		onprepare: (m: Message) => void;
		onmyself: () => void;
	} = $props();

	type Tab = "email" | "preview" | "pdf";
	let tab = $state<Tab>("email");
	let email = $state<Email | null>(null);
	let composed = $state<Message | null>(null);
	let loadError = $state("");
	let to = $state<string[]>([]);
	let cc = $state<string[]>([]);
	let bcc = $state<string[]>([]);
	let pending = $state({ to: "", cc: "", bcc: "" });
	let subject = $state("");
	let body = $state("");
	let html = $state("");

	const message = (): Message => {
		const add = (list: string[], typed: string) => [
			...list,
			...(typed.trim() ? [typed.trim()] : []),
		];
		return {
			to: add(to, pending.to),
			cc: add(cc, pending.cc),
			bcc: add(bcc, pending.bcc),
			subject,
			body,
		};
	};

	/** Fills the email from the template. Fields I changed keep my text unless `all`. */
	export async function compose(all = true) {
		if (!invoice) return;
		loadError = "";
		try {
			const e = reminder
				? await commands.reminderEmail(reminder)
				: await commands.invoiceEmail($state.snapshot(invoice) as Invoice);
			const fresh: Message = { to: e.to, cc: e.cc, bcc: e.bcc, subject: e.subject, body: e.body };
			const was = composed;
			const keep = <T,>(mine: T, old: T | undefined, next: T) =>
				!all && was && JSON.stringify(mine) !== JSON.stringify(old) ? mine : next;
			to = keep(to, was?.to, fresh.to);
			cc = keep(cc, was?.cc, fresh.cc);
			bcc = keep(bcc, was?.bcc, fresh.bcc);
			subject = keep(subject, was?.subject, fresh.subject);
			body = keep(body, was?.body, fresh.body);
			composed = fresh;
			email = e;
		} catch (err) {
			email = null;
			loadError = errorText(err);
		}
	}

	let wasOpen = false;
	$effect(() => {
		if (open && !wasOpen) {
			tab = "email";
			pending = { to: "", cc: "", bcc: "" };
			composed = null;
			compose(true);
		}
		wasOpen = open;
	});

	async function showPreview() {
		tab = "preview";
		if (!invoice) return;
		try {
			html = await commands.invoiceEmailPreview($state.snapshot(invoice) as Invoice, body);
		} catch (err) {
			html = "";
			loadError = errorText(err);
		}
	}

	const account = $derived(email?.account ?? null);
	const noPassword = $derived(account !== null && !account.has_password);
	const ready = $derived(!!pages && !pagesError && !busy);
	const TABS: { id: Tab; label: string }[] = [
		{ id: "email", label: "Email" },
		{ id: "preview", label: "Email preview" },
		{ id: "pdf", label: "PDF" },
	];
</script>

<Dialog bind:open class="sm:max-w-3xl" {title} {description}>
	<div class="flex flex-col gap-4">
		<div role="tablist" aria-label="Send" class="flex w-fit gap-1 rounded-full bg-muted p-1">
			{#each TABS as t (t.id)}
				<button
					type="button"
					role="tab"
					aria-selected={tab === t.id}
					class={[
						"h-8 rounded-full border px-3 text-sm whitespace-nowrap outline-none focus-visible:ring-3 focus-visible:ring-ring/50",
						tab === t.id
							? "surface-item glass-rim text-foreground"
							: "border-transparent text-muted-foreground hover:bg-hover hover:text-foreground",
					]}
					onclick={() => (t.id === "preview" ? showPreview() : (tab = t.id))}
				>
					{t.label}
				</button>
			{/each}
		</div>

		{#if error}
			<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
				{error}
			</p>
		{/if}
		{#if loadError}
			<p role="alert" class="rounded-md border border-destructive/40 p-3 text-sm text-destructive">
				{loadError}
			</p>
		{/if}

		<div
			role="tabpanel"
			aria-label={TABS.find((t) => t.id === tab)?.label}
			class="max-h-[62vh] overflow-y-auto"
		>
			{#if tab === "email"}
				<div class="flex flex-col gap-3">
					{#if email && !account}
						<p class="text-sm text-muted-foreground">
							No email account yet. Prepare email opens your mail app with this message and shows
							the PDF to attach, or add an account in Settings, Email.
						</p>
					{:else if account}
						<p class="text-sm text-muted-foreground">
							From {account.name}, {account.email}{account.bcc_self ? ", with a copy to you" : ""}.
						</p>
						{#if noPassword}
							<p role="alert" class="text-sm text-destructive">
								{account.name} has no password on this computer: add it in Settings, Email.
							</p>
						{/if}
					{/if}
					<TagInput label="To" type="email" bind:values={to} bind:pending={pending.to} />
					<div class="grid gap-3 sm:grid-cols-2">
						<TagInput label="Cc" type="email" bind:values={cc} bind:pending={pending.cc} />
						<TagInput label="Bcc" type="email" bind:values={bcc} bind:pending={pending.bcc} />
					</div>
					<Input label="Subject" bind:value={subject} />
					<Textarea
						label="Message"
						bind:value={body}
						rows={8}
						description={`From the template "${email?.template ?? "default"}", in Markdown: **bold**, lists, links.`}
					/>
					{#if email?.warnings.length}
						<ul class="list-disc pl-5 text-sm text-muted-foreground" aria-label="Template warnings">
							{#each email.warnings as w (w)}<li>{w}</li>{/each}
						</ul>
					{/if}
				</div>
			{:else if tab === "preview"}
				<div class="rounded-xl border border-border bg-muted p-2">
					<iframe
						title="Email preview"
						sandbox=""
						srcdoc={html}
						class="h-[52vh] w-full rounded-lg border-0"
					></iframe>
				</div>
				<p class="mt-2 text-sm text-muted-foreground">The PDF goes with it as an attachment.</p>
			{:else}
				<PdfPages {pages} error={pagesError} />
			{/if}
		</div>
	</div>
	{#snippet footer()}
		<Button variant="secondary" disabled={!ready} onclick={onmyself}>I sent it myself</Button>
		{#if account}
			<Button disabled={!ready || !email || noPassword} onclick={() => onemail(message())}>
				{busy ? "Sending" : reminder ? "Send reminder" : "Send email"}
			</Button>
		{:else}
			<Button disabled={!ready || !email} onclick={() => onprepare(message())}>
				Prepare email
			</Button>
		{/if}
	{/snippet}
</Dialog>
