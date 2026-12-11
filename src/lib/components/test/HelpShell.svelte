<!-- Test harness: the shell around a screen that has help, or none (`help` false). -->
<script lang="ts">
	import AppShell from "../AppShell.svelte";
	import PaneHelp from "../record/PaneHelp.svelte";

	let { help = true }: { help?: boolean } = $props();
</script>

<AppShell section="clients" title="Clients" onnavigate={() => {}}>
	<p>Content</p>
	{#if help}
		<PaneHelp about="About clients" text="A client is someone you invoice." />
	{/if}
</AppShell>
