<!--
  PaneHelp: says what the current screen is for. In the app the shell shows it behind a round ?
  fixed in the pane's bottom-right corner, and pads the pane's end so the last row scrolls clear
  of it (AppShell). Outside the shell (a component test) the ? renders here instead.
  <PaneHelp about="About clients" text="A client is someone you invoice." />
-->
<script lang="ts">
	import { HelpButton } from "$lib/ui";
	import { useShell } from "../shell.svelte";

	let { about, text }: { about: string; text: string } = $props();

	const shell = useShell();
	$effect(() => {
		if (!shell) return;
		const help = { about, text };
		shell.help = help;
		return () => {
			if (shell.help === help) shell.help = null;
		};
	});
</script>

{#if !shell}
	<HelpButton label={about} {text} side="top" floating />
{/if}
