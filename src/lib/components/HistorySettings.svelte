<!--
  HistorySettings: the open vault's history on this computer (F034, decision 0021). Off until
  "Keep history"; then every change is recorded, in the app's own folder and never in the vault,
  and the latest ones are listed. Pushing goes to a repository the user names, now or after each
  change. Stopping asks whether to keep or delete what's recorded.
-->
<script lang="ts">
	import { onMount } from "svelte";
	import { commands, errorText, onVaultChanged, type HistoryView } from "$lib/api";
	import { Button, Checkbox, Dialog, Input } from "$lib/ui";

	let view = $state<HistoryView | null>(null);
	let remote = $state("");
	let error = $state("");
	let busy = $state(false);
	let stopping = $state(false);

	async function run(job: () => Promise<HistoryView>) {
		busy = true;
		error = "";
		try {
			view = await job();
			remote = view.remote ?? "";
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}

	$effect(() => {
		run(() => commands.vaultHistory());
	});

	// A change is recorded on its own thread as the change is reported: look again a moment later.
	onMount(() =>
		onVaultChanged(() => {
			if (!view?.on) return;
			setTimeout(() => {
				commands.vaultHistory().then(
					(v) => (view = v),
					() => {},
				);
			}, 800);
		}),
	);

	function stop(remove: boolean) {
		stopping = false;
		run(() => commands.setVaultHistory(false, remove));
	}

	function when(at: string): string {
		return at.slice(0, 16).replace("T", " ");
	}
</script>

<div class="flex flex-col gap-3 text-sm">
	<h3 class="font-medium">History</h3>
	{#if view && !view.on}
		<p class="text-muted-foreground">
			Keep a record of every change to this vault, to see what changed and when, and to get an earlier version
			back. It's kept on this computer, in the app's own folder, never in the vault, so sync services don't touch
			it.
		</p>
		<div>
			<Button variant="secondary" disabled={busy} onclick={() => run(() => commands.setVaultHistory(true, false))}>
				Keep history
			</Button>
		</div>
	{:else if view}
		<p class="text-muted-foreground">Every change is recorded on this computer, latest first.</p>
		<ul class="flex flex-col gap-1" aria-label="Recent changes">
			{#each view.entries as c (c.id)}
				<li class="flex gap-3">
					<span class="shrink-0 text-muted-foreground tabular-nums">{when(c.at)}</span>
					<span>{c.message}</span>
				</li>
			{/each}
		</ul>

		<div class="flex flex-col gap-3 pt-2">
			<Input
				label="Push to"
				placeholder="git@github.com:you/invoices.git"
				description="Your own private repository. The vault holds client and business data: push only where only you can see it."
				bind:value={remote}
			/>
			<div class="flex flex-wrap items-center gap-3">
				<Button
					variant="secondary"
					disabled={busy || remote.trim() === (view.remote ?? "")}
					onclick={() => run(() => commands.setHistoryRemote(remote, view?.push_after ?? false))}
				>
					Save repository
				</Button>
				<Button
					variant="secondary"
					disabled={busy || !view.remote || !view.git}
					onclick={() => run(() => commands.pushHistory())}
				>
					Push now
				</Button>
			</div>
			<Checkbox
				label="Push after each change"
				checked={view.push_after}
				disabled={!view.remote || !view.git}
				onchange={(on) => run(() => commands.setHistoryRemote(view?.remote ?? null, on))}
			/>
			{#if !view.git}
				<p class="text-muted-foreground">Pushing needs git on this computer.</p>
			{/if}
			{#if view.pushed}
				<p role="status" class="text-muted-foreground">{view.pushed}</p>
			{/if}
		</div>

		<div>
			<Button variant="secondary" disabled={busy} onclick={() => (stopping = true)}>Stop keeping history</Button>
		</div>
	{/if}
	{#if error}<p role="alert" class="text-destructive">{error}</p>{/if}
</div>

<Dialog
	bind:open={stopping}
	title="Stop keeping history"
	description="Keep what's recorded, to go on from there if you start again, or delete it from this computer."
>
	{#snippet footer()}
		<Button variant="secondary" onclick={() => stop(false)}>Keep what's recorded</Button>
		<Button onclick={() => stop(true)}>Delete it</Button>
	{/snippet}
</Dialog>
