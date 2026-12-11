<!--
  ManageButton: "Manage tax codes", "Manage blocks"… on a form, next to the field that picks one.
  Opens that Settings tab (asking about unsaved changes first). The cog marks it as setup, the
  same cog as a card's manage menu.
  <ManageButton tab="tax">Manage tax codes</ManageButton>
-->
<script lang="ts">
	import type { Snippet } from "svelte";
	import { Settings } from "@lucide/svelte";
	import { Button } from "$lib/ui";
	import { useShell, type SettingsTab } from "./shell.svelte";

	let { tab, children }: { tab: SettingsTab; children: Snippet } = $props();
	const shell = useShell();
</script>

<Button variant="secondary" onclick={() => shell?.manage(tab)}>
	<Settings />
	{@render children()}
</Button>
