<!-- Test harness: the shell with sections that switch, each showing a FakeScreen. -->
<script lang="ts">
	import AppShell, { type Section } from "../AppShell.svelte";
	import FakeScreen from "./FakeScreen.svelte";

	/** A leave guard every screen sets, like one with unsaved changes. */
	let { guard }: { guard?: () => Promise<boolean> } = $props();
	let section = $state<Section>("overview");
</script>

<AppShell {section} title={section} onnavigate={(s) => (section = s)}>
	{#key section}<FakeScreen {section} {guard} />{/key}
</AppShell>
