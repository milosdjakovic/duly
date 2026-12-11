<!-- Test harness: a Settings screen inside the real shell, so top-bar Save and the leave guard work. -->
<script lang="ts">
	import type { Component } from "svelte";
	import AppShell, { type Section } from "../../AppShell.svelte";

	let { screen: Screen }: { screen: Component } = $props();
	let section = $state<Section>("settings");
</script>

<AppShell {section} title="Settings" onnavigate={(s) => (section = s)}>
	{#if section === "settings"}<Screen />{:else}<p>Section {section}</p>{/if}
</AppShell>
