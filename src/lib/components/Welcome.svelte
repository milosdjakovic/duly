<!--
  Welcome: shown when no vault is open (first run, last vault missing) and for "Switch vault".
  Every folder the user picks is checked by Rust first; anything that would write asks here.
-->
<script lang="ts">
	import {
		commands,
		errorText,
		folderName,
		pickFolder,
		type FolderState,
		type Found,
		type Outcome,
		type Status,
	} from "$lib/api";
	import { Button, Input } from "$lib/ui";
	import TitleBar from "./TitleBar.svelte";

	let {
		status,
		onopened,
		onchange,
		onback,
	}: {
		status: Status;
		/** A vault is open now; reload the app status. */
		onopened: () => void;
		/** The recent list changed. */
		onchange: (status: Status) => void;
		/** Shown when switching from an open vault: go back to it. */
		onback?: () => void;
	} = $props();

	/** A folder that was refused, with what the user tried to do with it. */
	type Refusal = {
		path: string;
		state: FolderState;
		via: "create" | "open";
		replacing: string | null;
	};

	let creating = $state(false);
	let name = $state("Invoices");
	let location = $state("");
	let refusal = $state<Refusal | null>(null);
	let busy = $state(false);
	let error = $state("");

	async function run(action: () => Promise<void>) {
		busy = true;
		error = "";
		try {
			await action();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	function handle(
		outcome: Outcome,
		path: string,
		via: Refusal["via"],
		replacing: string | null = null,
	) {
		if (outcome.result === "ready") {
			refusal = null;
			onopened();
		} else {
			refusal = { path, state: outcome.state, via, replacing };
		}
	}

	async function startCreating() {
		creating = true;
		refusal = null;
		if (!location) await run(async () => void (location = await commands.suggestedVaultPath()));
	}

	async function changeLocation() {
		const picked = await pickFolder("Where should the vault be?", location || undefined);
		if (picked) location = picked;
	}

	const create = (insideOtherFiles = false) =>
		run(async () =>
			handle(
				await commands.createVault(location, name.trim(), insideOtherFiles, null),
				location,
				"create",
			),
		);

	const openPath = (path: string, replacing: string | null = null) =>
		run(async () => handle(await commands.openVault(path, replacing), path, "open", replacing));

	async function chooseAndOpen(replacing: string | null = null) {
		const picked = await pickFolder(replacing ? "Where is the vault now?" : "Open a vault");
		if (picked) await openPath(picked, replacing);
	}

	// `replacing`: the missing recent entry this folder was located for; it's replaced on success.
	const makeVault = (path: string, replacing: string | null = null) =>
		run(async () =>
			handle(
				await commands.createVault(path, folderName(path), true, replacing),
				path,
				"open",
				replacing,
			),
		);

	const repair = (path: string, replacing: string | null = null) =>
		run(async () => handle(await commands.repairVault(path, replacing), path, "open", replacing));

	const forget = (path: string) => run(async () => onchange(await commands.forgetVault(path)));

	function describeFound(found: Found): string {
		const parts: [number, string, string][] = [
			[found.invoices, "invoice", "invoices"],
			[found.clients, "client", "clients"],
			[found.identities, "identity", "identities"],
			[found.schedules, "schedule", "schedules"],
		];
		const text = parts
			.filter(([n]) => n > 0)
			.map(([n, one, many]) => `${n} ${n === 1 ? one : many}`);
		return text.length ? text.join(", ") : "No invoices or clients found";
	}
</script>

{#snippet folderState(state: FolderState, path: string)}
	{#if state.state === "missing"}
		<p>The folder isn't there. It may have been moved or renamed, or its drive isn't connected.</p>
	{:else if state.state === "unreachable"}
		<p>The folder couldn't be read: {state.message}</p>
	{:else if state.state === "too_new"}
		<p>
			This vault was made by a newer version of the app (format {state.found}; this version reads up
			to
			{state.supported}). Update the app to open it. Nothing was changed.
		</p>
	{:else if state.state === "damaged"}
		<p>This looks like a vault, but it can't be opened as it is.</p>
		<p class="font-medium">{describeFound(state.found)}</p>
		<p class="text-muted-foreground">
			{state.problem}{state.line ? ` (line ${state.line})` : ""}
		</p>
		<p class="text-muted-foreground">
			Repair writes a fresh vault.toml. An unreadable one is kept next to it as vault.toml.broken-
			with the date and time; no other file is changed.
		</p>
	{:else if state.state === "vault"}
		<p>There's already a vault here: {state.name}.</p>
	{:else}
		<p>This folder isn't a vault yet.</p>
	{/if}
	<p class="font-mono text-xs break-all text-muted-foreground">{path}</p>
{/snippet}

<TitleBar overlay>
	{#if onback}
		<div class="ml-auto"><Button variant="tertiary" onclick={onback}>Back</Button></div>
	{/if}
</TitleBar>
<main class="h-full overflow-y-auto">
	<div class="flex min-h-full items-center justify-center px-10 py-16">
		<div class="flex w-full max-w-xl flex-col gap-8">
			<div class="flex flex-col items-center gap-2 text-center">
				<h1 class="text-2xl font-semibold">Welcome</h1>
				<p class="max-w-md text-sm text-muted-foreground">
					Your invoices live in a vault: a folder of plain files that you choose. It can be in a
					synced folder.
				</p>
			</div>

			{#if status.warning}
				<p role="status" class="rounded-md border border-border bg-muted p-3 text-sm">
					{status.warning}
				</p>
			{/if}

			{#if status.notice && !refusal}
				<section
					aria-labelledby="notice-title"
					class="flex flex-col gap-3 rounded-md border border-border bg-muted p-4 text-sm"
				>
					<h2 id="notice-title" class="font-semibold">Couldn't open {status.notice.name}</h2>
					{@render folderState(status.notice.state, status.notice.path)}
					<div class="flex flex-wrap gap-2">
						{#if status.notice.state.state === "damaged"}
							<Button disabled={busy} onclick={() => repair(status.notice!.path)}>Repair</Button>
						{:else}
							<Button disabled={busy} onclick={() => openPath(status.notice!.path)}>
								Try again
							</Button>
						{/if}
						<Button
							variant="secondary"
							disabled={busy}
							onclick={() => chooseAndOpen(status.notice!.path)}
						>
							Locate
						</Button>
						<Button variant="secondary" disabled={busy} onclick={() => chooseAndOpen()}>
							Open another
						</Button>
					</div>
				</section>
			{/if}

			{#if refusal}
				{@const r = refusal}
				<section class="flex flex-col gap-3 rounded-md border border-border p-4 text-sm">
					{#if r.via === "create" && r.state.state === "not_a_vault"}
						<h2 class="font-semibold">Create the vault inside this folder?</h2>
						<p>
							It already has {r.state.items}
							{r.state.items === 1 ? "item" : "items"}. They stay as they are; the app only adds its
							own files.
						</p>
						<p class="font-mono text-xs break-all text-muted-foreground">{r.path}</p>
					{:else}
						{@render folderState(r.state, r.path)}
					{/if}
					<div class="flex flex-wrap gap-2">
						{#if r.via === "create" && r.state.state === "not_a_vault"}
							<Button disabled={busy} onclick={() => create(true)}>Create here</Button>
						{:else if r.state.state === "vault"}
							<Button disabled={busy} onclick={() => openPath(r.path)}>Open it</Button>
						{:else if r.state.state === "not_a_vault" || r.state.state === "empty"}
							<Button disabled={busy} onclick={() => makeVault(r.path, r.replacing)}>
								Make it a vault
							</Button>
						{:else if r.state.state === "damaged"}
							<Button disabled={busy} onclick={() => repair(r.path, r.replacing)}>Repair</Button>
						{:else if r.state.state === "missing" || r.state.state === "unreachable"}
							<Button disabled={busy} onclick={() => openPath(r.path, r.replacing)}>
								Try again
							</Button>
						{/if}
						<Button variant="secondary" disabled={busy} onclick={() => (refusal = null)}>
							Choose another folder
						</Button>
					</div>
				</section>
			{/if}

			{#if creating}
				<form
					class="flex flex-col gap-4 rounded-md border border-border p-4"
					onsubmit={(e) => {
						e.preventDefault();
						create();
					}}
				>
					<h2 class="font-semibold">New vault</h2>
					<Input label="Name" bind:value={name} required />
					<div class="flex items-end gap-2">
						<div class="flex-1"><Input label="Location" value={location} readonly /></div>
						<Button type="button" variant="secondary" onclick={changeLocation}>Change</Button>
					</div>
					<div class="flex gap-2">
						<Button type="submit" disabled={busy || !name.trim() || !location}>Create vault</Button>
						<Button type="button" variant="tertiary" onclick={() => (creating = false)}>
							Cancel
						</Button>
					</div>
				</form>
			{:else}
				<div class="flex flex-wrap justify-center gap-3">
					<Button onclick={startCreating}>Create a new vault</Button>
					<Button variant="secondary" onclick={() => chooseAndOpen()}>
						Open an existing vault
					</Button>
				</div>
			{/if}

			{#if error}<p role="alert" class="text-sm text-destructive">{error}</p>{/if}

			{#if status.recent.length}
				<section class="flex flex-col gap-2">
					<h2 id="recent-title" class="text-sm font-semibold text-muted-foreground">
						Recent vaults
					</h2>
					<ul aria-labelledby="recent-title" class="flex flex-col gap-2">
						{#each status.recent as r (r.path)}
							<li class="flex items-center gap-3 rounded-md border border-border px-4 py-3">
								<div class="flex min-w-0 flex-1 flex-col">
									<strong class="font-medium">{r.name}</strong>
									<span class="clip-end font-mono text-xs text-muted-foreground">{r.path}</span>
								</div>
								{#if r.missing}
									<span
										class="rounded-sm border border-border px-1.5 text-xs text-muted-foreground"
									>
										Missing
									</span>
								{/if}
								<Button
									variant="secondary"
									aria-label="Open {r.name}"
									disabled={busy}
									onclick={() => openPath(r.path)}
								>
									Open
								</Button>
								<Button
									variant="danger"
									aria-label="Remove {r.name} from the list"
									title="Remove from the list (the folder is kept)"
									onclick={() => forget(r.path)}
								>
									Remove
								</Button>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		</div>
	</div>
</main>
