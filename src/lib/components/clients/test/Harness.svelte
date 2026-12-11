<!-- Test harness: Clients inside the real shell, so top-bar actions and the leave guard work. -->
<script lang="ts">
	import AppShell, { type Section } from "../../AppShell.svelte";
	import Clients from "../Clients.svelte";

	let { onnavigate = () => {} }: { onnavigate?: (s: Section) => void } = $props();
	let section = $state<Section>("clients");
</script>

<AppShell
	{section}
	title="Clients"
	onnavigate={(s) => {
		section = s;
		onnavigate(s);
	}}
>
	{#if section === "clients"}<Clients />{:else}<p>Section {section}</p>{/if}
</AppShell>
