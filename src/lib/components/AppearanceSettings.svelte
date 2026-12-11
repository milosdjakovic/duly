<!--
  AppearanceSettings: light, dark or the system's, for this computer only (F029). Applies at once;
  the window takes the theme and the page follows it ($lib/api/theme.ts).
-->
<script lang="ts">
	import { commands } from "$lib/api";
	import { Select } from "$lib/ui";

	const ITEMS = [
		{ value: "system", label: "System" },
		{ value: "light", label: "Light" },
		{ value: "dark", label: "Dark" },
	];

	let value = $state("system");
	let error = $state<string | null>(null);

	$effect(() => {
		commands.appearance().then(
			(a) => (value = a),
			() => {},
		);
	});

	async function choose(v: string) {
		const before = value;
		value = v;
		try {
			await commands.setAppearance(v);
			error = null;
		} catch {
			value = before;
			error = "The appearance couldn't be saved.";
		}
	}
</script>

<section aria-label="Appearance" class="flex max-w-md flex-col gap-4">
	<Select
		label="Theme"
		items={ITEMS}
		{value}
		onchange={choose}
	/>
	{#if error}
		<p role="alert" class="text-sm text-destructive">{error}</p>
	{/if}
</section>
