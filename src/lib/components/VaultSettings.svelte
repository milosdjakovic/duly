<!-- VaultSettings: Settings → Vault. Shows the open vault and offers switching, revealing, guide restore, and the history (HistorySettings). -->
<script lang="ts">
	import HistorySettings from "./HistorySettings.svelte";
	import { commands, errorText, type OpenVault } from "$lib/api";
	import { Button } from "$lib/ui";

	let { vault, onswitch }: { vault: OpenVault; onswitch: () => void } = $props();

	let message = $state("");
	let error = $state("");

	const fileManager = navigator.userAgent.includes("Mac")
		? "Finder"
		: navigator.userAgent.includes("Windows")
			? "Explorer"
			: "Files";

	async function run(action: () => Promise<unknown>, done = "") {
		error = "";
		message = "";
		try {
			await action();
			message = done;
		} catch (e) {
			error = errorText(e);
		}
	}
</script>

<section aria-label="Vault" class="flex flex-col gap-4">
	<dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
		<dt class="text-muted-foreground">Name</dt>
		<dd>{vault.name}</dd>
		<dt class="text-muted-foreground">Folder</dt>
		<dd class="font-mono text-xs break-all">{vault.path}</dd>
	</dl>
	<div class="flex flex-wrap gap-2">
		<Button variant="secondary" onclick={() => run(() => commands.revealVault())}>
			Show in {fileManager}
		</Button>
		<Button variant="secondary" onclick={onswitch}>Switch vault</Button>
	</div>

	<div class="flex flex-col gap-2 text-sm">
		<h3 class="font-medium">Agent guide</h3>
		<p class="text-muted-foreground">
			AGENTS.md (and CLAUDE.md) tell AI agents what this folder is and how to edit it safely. The
			app updates its own section; your additions stay.
		</p>
		<div>
			<Button
				variant="secondary"
				onclick={() =>
					run(
						() => commands.restoreAgentGuide(),
						"AGENTS.md and CLAUDE.md are in the vault again.",
					)}
			>
				Restore agent guide
			</Button>
		</div>
	</div>

	<HistorySettings />

	{#if message}<p role="status" class="text-sm text-muted-foreground">{message}</p>{/if}
	{#if error}<p role="alert" class="text-sm text-destructive">{error}</p>{/if}
</section>
