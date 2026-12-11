<!-- Test screen: a list with one record, reporting where it is and reopening places like the real ones. -->
<script lang="ts">
	import { onMount } from "svelte";
	import { Button } from "$lib/ui";
	import { useShell } from "../shell.svelte";

	let { section, guard }: { section: string; guard?: () => Promise<boolean> } = $props();
	const shell = useShell();
	$effect(() => {
		if (!shell || !guard) return;
		shell.guard = guard;
		return () => {
			shell.guard = null;
		};
	});
	let open = $state<string | null>(null);
	onMount(() => shell?.reopens(section, (record) => (open = record)));
	$effect(() => {
		shell?.here(section, open, open ? `Record ${open}` : section);
	});
	$effect(() => {
		if (!shell) return;
		shell.primary = open
			? { label: "Save", onclick: () => {} }
			: { label: `Add to ${section}`, onclick: () => (open = "example") };
		return () => {
			shell.primary = null;
		};
	});
</script>

<p>Showing {open ?? `the ${section} list`}</p>
<!-- Like openInvoice: a screen asking for its own section to show a record it just set. -->
<Button onclick={() => shell?.go(section as Parameters<NonNullable<typeof shell>["go"]>[0])}>Ask for {section}</Button>
<button onclick={() => (open = "example")}>Open example</button>
