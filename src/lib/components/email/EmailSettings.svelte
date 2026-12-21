<!--
  EmailSettings: Settings → Email, its Accounts section. The accounts invoices are emailed from (decision 0025): add one
  from a preset, change it, send a test email, delete it. Everything but the password is saved in
  vault.toml; the password goes to the system keychain and never comes back to the screen. Google
  and Microsoft accounts sign in in the browser instead (#6): Rust keeps what lets Duly send in the
  keychain, and the form only learns the address signed in as.
-->
<script lang="ts">
	import RecordRow from "../record/RecordRow.svelte";
	import RecordRows from "../record/RecordRows.svelte";
	import { onMount } from "svelte";
	import { ArrowLeft, Pencil, Plus } from "@lucide/svelte";
	import {
		commands,
		errorText,
		onVaultChanged,
		touches,
		type AccountView,
		type EmailAccount,
		type Preset,
	} from "$lib/api";
	import { Button, Checkbox, Dialog, Disclosure, Input, Loading, Select } from "$lib/ui";
	import { useShell } from "../shell.svelte";

	/** Told when an editor opens or closes, so Settings → Email can give it the tab. */
	let { onediting = () => {} }: { onediting?: (on: boolean) => void } = $props();

	type Form = {
		old: string | null;
		preset: string;
		name: string;
		email: string;
		fromName: string;
		host: string;
		port: string;
		security: string;
		username: string;
		password: string;
		bccSelf: boolean;
		saveToSent: boolean;
		imapHost: string;
		imapPort: string;
		sentFolder: string;
		hasPassword: boolean;
		/** `google` or `microsoft`: signed in, no password or server. */
		provider: string | null;
		/** The address signed in as. */
		signedInAs: string;
		clientId: string;
		clientSecret: string;
		extra: EmailAccount;
	};

	let accounts = $state<AccountView[]>([]);
	let presets = $state<Preset[]>([]);
	let revision = $state("");
	let loaded = $state(false);
	let error = $state("");
	let notice = $state("");
	let editing = $state<Form | null>(null);
	let snapshot = $state("");
	let saving = $state(false);
	let testing = $state(false);
	let signingIn = $state(false);
	let confirmDelete = $state(false);
	let answer = $state<((leave: boolean) => void) | null>(null);

	const SECURITY = [
		{ value: "starttls", label: "STARTTLS (usually port 587)" },
		{ value: "tls", label: "TLS (usually port 465)" },
		{ value: "none", label: "None, for a server on this computer" },
	];

	const snap = (f: Form) =>
		JSON.stringify([
			f.name,
			f.email,
			f.fromName,
			f.host,
			f.port,
			f.security,
			f.username,
			f.password,
			f.bccSelf,
			f.saveToSent,
			f.imapHost,
			f.imapPort,
			f.sentFolder,
			f.provider,
			f.signedInAs,
			f.clientId,
			f.clientSecret,
		]);
	const dirty = $derived(editing !== null && snap(editing) !== snapshot);
	const help = $derived(presets.find((p) => p.id === editing?.preset)?.help ?? "");
	/** The provider files what goes through its SMTP in Sent itself (MAIL-19). */
	const savesSent = $derived(presets.find((p) => p.id === editing?.preset)?.saves_sent ?? false);

	async function refresh() {
		try {
			const s = await commands.emailAccounts();
			accounts = s.accounts;
			revision = s.revision;
			error = "";
		} catch (e) {
			error = errorText(e);
		} finally {
			loaded = true;
		}
	}

	onMount(() => {
		refresh();
		commands.emailPresets().then((p) => (presets = p));
		return onVaultChanged((paths) => {
			if (touches(paths, "vault.toml") && !editing) refresh();
		});
	});

	$effect(() => {
		commands.setUnsaved(dirty).catch(() => {});
	});
	onMount(() => () => {
		commands.setUnsaved(false).catch(() => {});
	});

	function presetFor(a: EmailAccount): string {
		if (a.provider) return presets.find((p) => p.provider === a.provider)?.id ?? a.provider;
		return presets.find((p) => p.host && p.host === a.host)?.id ?? "other";
	}
	const LABELS: Record<string, string> = { google: "Google", microsoft: "Microsoft" };
	const SERVICES: Record<string, string> = { google: "Gmail", microsoft: "Outlook" };
	const providerName = (id: string | null | undefined) => (id ? (LABELS[id] ?? id) : "");

	function open(view: AccountView | null) {
		const a = view?.account;
		const f: Form = {
			old: a?.id ?? null,
			preset: a ? presetFor(a) : "",
			name: a?.name ?? "",
			email: a?.email ?? "",
			fromName: a?.from_name ?? "",
			host: a?.host ?? "",
			port: a ? String(a.port) : "",
			security: a?.security || "starttls",
			username: a?.username ?? "",
			password: "",
			bccSelf: a?.bcc_self ?? false,
			saveToSent: a?.save_to_sent ?? false,
			imapHost: a?.imap_host ?? "",
			imapPort: a?.imap_port ? String(a.imap_port) : "",
			sentFolder: a?.sent_folder ?? "",
			hasPassword: view?.has_password ?? false,
			provider: a?.provider ?? null,
			signedInAs: a?.provider && view?.has_password ? a.username || a.email : "",
			clientId: a?.client_id ?? "",
			clientSecret: "",
			extra: a ?? ({} as EmailAccount),
		};
		editing = f;
		snapshot = snap(f);
		notice = "";
		error = "";
	}

	function choose(id: string) {
		if (!editing) return;
		const p = presets.find((x) => x.id === id);
		editing.preset = id;
		if (!p) return;
		editing.provider = p.provider ?? null;
		if (p.host || !editing.host) editing.host = p.host;
		editing.port = String(p.port);
		editing.security = p.security;
		if (!editing.name.trim()) editing.name = p.id === "other" ? "" : p.label;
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
		if (await mayLeave()) editing = null;
	}

	async function save(): Promise<boolean> {
		if (!editing || saving) return false;
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		const f = editing;
		const account: EmailAccount = {
			...f.extra,
			id: f.old ?? "",
			name: f.name,
			email: f.email,
			from_name: f.fromName.trim() || null,
			host: f.host,
			port: Number(f.port) || 0,
			security: f.security,
			username: (f.provider ? f.signedInAs : f.username).trim() || null,
			bcc_self: f.bccSelf,
			save_to_sent: f.provider ? false : f.saveToSent,
			provider: f.provider,
			client_id: f.provider ? f.clientId.trim() || null : null,
			imap_host: f.imapHost.trim() || null,
			imap_port: Number(f.imapPort) || null,
			sent_folder: f.sentFolder.trim() || null,
		};
		saving = true;
		error = "";
		try {
			// A signed-in account has no password: only its own client's secret, if typed.
			const typed = f.provider ? (f.provider === "google" ? f.clientSecret : "") : f.password;
			const password = typed.trim() ? typed : null;
			let r = await commands.saveEmailAccount(f.old, account, password, revision);
			if (r.result === "changed_on_disk") {
				await refresh();
				r = await commands.saveEmailAccount(f.old, account, password, revision);
			}
			if (r.result === "changed_on_disk") {
				error = "vault.toml keeps changing outside the app. Try again in a moment.";
				return false;
			}
			await refresh();
			const view = accounts.find((a) => a.account.id === r.id);
			open(view ?? null);
			notice = "Saved.";
			return true;
		} catch (e) {
			error = errorText(e);
			return false;
		} finally {
			saving = false;
		}
	}

	async function test() {
		if (!editing) return;
		if (dirty && !(await save())) return;
		const id = editing?.old;
		if (!id) return;
		testing = true;
		notice = "";
		error = "";
		try {
			await commands.sendTestEmail(id);
			notice = editing?.provider
				? `A test email went to ${editing.email} through ${SERVICES[editing.provider] ?? providerName(editing.provider)}, which keeps it in Sent. Check that it arrived.`
				: editing?.saveToSent
				? `A test email went to ${editing?.email}, and its copy is in your Sent folder. Check that both arrived.`
				: `A test email went to ${editing?.email}. Check that it arrived.`;
		} catch (e) {
			error = errorText(e);
		} finally {
			testing = false;
		}
	}

	/** Sign-in in the browser; Rust waits for it and keeps the token. */
	async function signIn() {
		const f = editing;
		if (!f?.provider || signingIn) return;
		signingIn = true;
		error = "";
		notice = "";
		try {
			const own = f.clientId.trim() || null;
			const secret = own && f.provider === "google" ? f.clientSecret.trim() || null : null;
			const email = await commands.signInEmail(f.provider, own, secret, f.signedInAs || null);
			if (editing !== f) return;
			f.signedInAs = email;
			f.hasPassword = true;
			if (!f.email.trim()) f.email = email;
		} catch (e) {
			error = errorText(e);
		} finally {
			signingIn = false;
		}
	}
	function cancelSignIn() {
		commands.cancelEmailSignIn().catch(() => {});
	}

	async function remove() {
		confirmDelete = false;
		const id = editing?.old;
		if (!id) return;
		try {
			let r = await commands.deleteEmailAccount(id, revision);
			if (r.result === "changed_on_disk") {
				await refresh();
				r = await commands.deleteEmailAccount(id, revision);
			}
			if (r.result === "changed_on_disk")
				error = "vault.toml keeps changing outside the app. Try again in a moment.";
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
		const bar = { label: "Save", onclick: () => save(), disabled: !dirty || saving, title: "Save (⌘S)" };
		shell.primary = bar;
		return () => {
			if (shell.primary === bar) shell.primary = null;
		};
	});
	$effect(() => onediting(editing !== null));
</script>

<svelte:window {onkeydown} />

{#snippet formBar()}
	{#if dirty}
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
			<Button icon variant="tertiary" aria-label="Back to email accounts" onclick={back}>
				<ArrowLeft />
			</Button>
			<h2 class="min-w-0 flex-1 clip-end text-xl font-semibold">
				{editing.old ? editing.name || editing.old : "New email account"}
			</h2>
		</div>
		<div class="grid gap-4 sm:grid-cols-2">
			<Select
				label="Provider"
				items={presets.map((p) => ({ value: p.id, label: p.label }))}
				value={editing.preset}
				placeholder="Choose your provider"
				onchange={choose}
			/>
			<Input label="Name" bind:value={editing.name} placeholder="Work Gmail" />
			{#if editing.provider}
				<div class="flex flex-col gap-2 sm:col-span-2">
					{#if signingIn}
						<p role="status" class="text-sm">
							Waiting for {providerName(editing.provider)} in your browser. Allow Duly there, then come back.
						</p>
						<Button variant="secondary" class="w-fit" onclick={cancelSignIn}>Cancel sign-in</Button>
					{:else if editing.signedInAs}
						<p class="text-sm">Signed in as {editing.signedInAs}.</p>
						<Button variant="secondary" class="w-fit" onclick={signIn}>
							Sign in again with {providerName(editing.provider)}
						</Button>
					{:else}
						<Button class="w-fit" onclick={signIn}>Sign in with {providerName(editing.provider)}</Button>
					{/if}
					<p class="text-sm text-muted-foreground">{help}</p>
				</div>
			{/if}
			<Input label="Your email address" type="email" bind:value={editing.email} />
			<Input
				label="Sender name"
				bind:value={editing.fromName}
				placeholder="Your company's name"
				description="Left empty, the company sending the invoice."
			/>
			{#if !editing.provider}
			<div class="sm:col-span-2">
				<Input
					label="Password"
					type="password"
					autocomplete="new-password"
					bind:value={editing.password}
					placeholder={editing.hasPassword ? "Saved in the keychain" : ""}
					description={(editing.hasPassword
						? "Saved in this computer's keychain, never in the vault. Type a new one to change it. "
						: "Kept in this computer's keychain, never in the vault. ") + help}
				/>
			</div>
			<Input label="Server" bind:value={editing.host} placeholder="smtp.example.com" />
			<Input label="Port" type="number" bind:value={editing.port} placeholder="587" />
			<Select label="Security" items={SECURITY} bind:value={editing.security} />
			<Input
				label="User name"
				bind:value={editing.username}
				placeholder={editing.email || "Your email address"}
				description="Left empty, your email address."
			/>
			{/if}
			<div class="sm:col-span-2">
				<Checkbox
					label="Send me a copy of every invoice email (as Bcc)"
					bind:checked={editing.bccSelf}
				/>
			</div>
			{#if editing.provider}
				<div class="sm:col-span-2">
					<Disclosure summary="Your own client ID">
						<p class="text-sm text-muted-foreground">
							Left empty, Duly's own. To sign in through an app you registered with {providerName(
								editing.provider,
							)} yourself, give its client ID{editing.provider === "google"
								? " and secret; the secret is kept in this computer's keychain, never in the vault"
								: ""}.
						</p>
						<div class="grid gap-4 sm:grid-cols-2">
							<Input label="Client ID" bind:value={editing.clientId} />
							{#if editing.provider === "google"}
								<Input
									label="Client secret"
									type="password"
									autocomplete="new-password"
									bind:value={editing.clientSecret}
									placeholder={editing.clientId && editing.hasPassword ? "Saved in the keychain" : ""}
								/>
							{/if}
						</div>
					</Disclosure>
				</div>
			{:else}
			<div class="flex flex-col gap-1 sm:col-span-2">
				<Checkbox label="Save a copy in my Sent folder" bind:checked={editing.saveToSent} />
				<p class="text-sm text-muted-foreground">
					{savesSent
						? "Gmail already puts what it sends in Sent: leave this off, or you'd have two."
						: "Every email the app sends, as it went, over IMAP with the same user name and password."}
				</p>
			</div>
			{#if editing.saveToSent}
				<Input
					label="IMAP server"
					bind:value={editing.imapHost}
					placeholder="imap.example.com"
					description="Left empty, the server above with imap. for smtp."
				/>
				<Input
					label="IMAP port"
					type="number"
					bind:value={editing.imapPort}
					placeholder="993"
					description="Over TLS."
				/>
				<div class="sm:col-span-2">
					<Input
						label="Sent folder"
						bind:value={editing.sentFolder}
						placeholder="Sent"
						description="Left empty, the folder your server marks as Sent."
					/>
				</div>
			{/if}
			{/if}
		</div>
		{#if editing.old}
			<section class="flex flex-wrap items-start gap-2 border-t border-border pt-6">
				<Button variant="secondary" disabled={testing} onclick={test}>
					{testing ? "Sending a test email" : "Send a test email"}
				</Button>
				<Button variant="danger" onclick={() => (confirmDelete = true)}>Delete account</Button>
			</section>
		{/if}
	{:else}
		<div class="flex items-start justify-between gap-3">
			<p class="max-w-prose text-sm text-muted-foreground">
				Invoices are emailed from your own account. Its password, or its sign-in with Google or
				Microsoft, stays in this computer's keychain; the rest is saved in the vault, so on another
				computer you only enter the password or sign in again.
			</p>
			<Button variant="secondary" onclick={() => open(null)}><Plus />Add account</Button>
		</div>
		{#if !loaded}
			<Loading />
		{:else if accounts.length}
			<RecordRows label="Email accounts" columns="minmax(0,1fr)">
				{#each accounts as view (view.account.id)}
					<RecordRow
						name={view.account.name}
						main={{ label: "Edit", icon: Pencil, onclick: () => open(view) }}
					>
						<span class="flex min-w-0 flex-col gap-1">
							<span class="font-medium">{view.account.name}</span>
							<span class="text-sm text-muted-foreground">
								{#if view.account.provider}
									{view.account.email}, signed in with {providerName(view.account.provider)}{view.has_password
										? ""
										: ". Not signed in on this computer yet"}
								{:else}
									{view.account.email}, {view.account.host}{view.has_password
										? ""
										: ". No password on this computer yet"}
								{/if}
							</span>
						</span>
					</RecordRow>
				{/each}
			</RecordRows>
		{:else}
			<p class="text-sm">
				No email accounts yet. Without one, you can still prepare emails yourself.
			</p>
		{/if}
	{/if}
</div>

<Dialog
	bind:open={confirmDelete}
	title="Delete the account {editing?.name}?"
	description="Its settings leave the vault and its password leaves the keychain. Invoices it sent keep their record."
>
	{#snippet footer()}
		<Button variant="danger" onclick={remove}>Delete</Button>
	{/snippet}
</Dialog>

<Dialog
	open={answer !== null}
	title="Save changes to this account?"
	description="Your changes will be lost if you don't save them."
	onclose={() => answer && reply(false)}
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => reply(true)}>Don't save</Button>
		<Button onclick={saveAndLeave}>Save</Button>
	{/snippet}
</Dialog>
