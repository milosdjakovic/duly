<!-- Test harness: Quotes inside the real shell, so top-bar actions and the leave guard work. -->
<script lang="ts">
	import AppShell, { type Section } from "../../AppShell.svelte";
	import Quotes from "../Quotes.svelte";

	let section = $state<Section>("quotes");
</script>

<AppShell {section} title="Quotes" onnavigate={(s) => (section = s)}>
	{#if section === "quotes"}<Quotes />{:else}<p>Section {section}</p>{/if}
</AppShell>
