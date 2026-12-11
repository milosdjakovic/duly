<!-- Test harness: Companies inside the real shell, so top-bar actions and the leave guard work. -->
<script lang="ts">
	import AppShell, { type Section } from "../../AppShell.svelte";
	import Companies from "../Companies.svelte";

	let { onnavigate = () => {} }: { onnavigate?: (s: Section) => void } = $props();
	let section = $state<Section>("companies");
</script>

<AppShell
	{section}
	title="Companies"
	onnavigate={(s) => {
		section = s;
		onnavigate(s);
	}}
>
	{#if section === "companies"}<Companies year={2026} />{:else}<p>Section {section}</p>{/if}
</AppShell>
