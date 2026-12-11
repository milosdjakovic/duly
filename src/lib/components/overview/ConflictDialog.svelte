<!--
  ConflictDialog: a record and the copy a sync service kept beside it (F017), side by side. I keep
  one; the other goes to the vault's trash, so nothing is lost.
  <ConflictDialog bind:open conflict={c} onresolved={refresh} />
-->
<script lang="ts">
	import { commands, errorText, type Conflict } from "$lib/api";
	import { Button, Dialog, Textarea } from "$lib/ui";

	let {
		open = $bindable(false),
		conflict,
		onresolved,
	}: { open?: boolean; conflict: Conflict; onresolved: () => void } = $props();

	let mine = $state("");
	let copy = $state("");
	let busy = $state(false);
	let error = $state("");

	$effect(() => {
		if (!open) return;
		error = "";
		mine = "";
		copy = "";
		commands.conflictTexts(conflict).then(
			(t) => {
				mine = t.original;
				copy = t.copy;
			},
			(e) => (error = errorText(e)),
		);
	});

	async function keep(theCopy: boolean) {
		busy = true;
		error = "";
		try {
			await commands.resolveConflict(conflict, theCopy);
			open = false;
			onresolved();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog
	bind:open
	class="sm:max-w-4xl"
	title={`Two versions of ${conflict.original}`}
	description="A sync service kept both. Keep one; the other goes to the vault's trash."
>
	<div class="grid gap-3 sm:grid-cols-2">
		<Textarea label="This file" value={mine} rows={14} readonly class="font-mono text-xs" />
		<Textarea
			label="The copy"
			value={copy}
			rows={14}
			readonly
			class="font-mono text-xs"
			description={conflict.copy}
		/>
	</div>
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
	{#snippet footer()}
		<Button variant="secondary" disabled={busy} onclick={() => keep(false)}>Keep this file</Button>
		<Button disabled={busy} onclick={() => keep(true)}>Keep the copy</Button>
	{/snippet}
</Dialog>
