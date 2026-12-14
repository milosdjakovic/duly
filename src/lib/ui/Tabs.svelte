<!--
  Tabs: a row of tabs in a pill, one selected (Settings, Reports, the send dialog). Arrow keys move
  between them, as in any tab list. `value` is the selected tab's id; `onchange` is called with the
  tab picked, and may refuse it (return false, or a promise of false) to keep the one there, e.g.
  while a form has unsaved changes. Each tab's element id is `<id>-<tab id>`, for the panel's
  aria-labelledby; `controls` names the panel.
  <Tabs label="Reports" items={[{ id: "income", label: "Income" }]} bind:value controls="panel" />
-->
<script lang="ts">
	export type TabItem = { id: string; label: string };

	let {
		label,
		items,
		value = $bindable(),
		onchange,
		controls,
		id: given,
		class: className = "",
	}: {
		label: string;
		items: TabItem[];
		value: string;
		onchange?: (id: string) => boolean | void | Promise<boolean | void>;
		controls?: string;
		id?: string;
		class?: string;
	} = $props();
	const uid = $props.id();
	const id = $derived(given ?? uid);

	async function pick(next: string) {
		if (next === value) return;
		if ((await onchange?.(next)) === false) return;
		value = next;
	}

	function onkeydown(e: KeyboardEvent) {
		const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
		if (!step) return;
		e.preventDefault();
		const at = items.findIndex((t) => t.id === value);
		const next = items[(at + step + items.length) % items.length];
		pick(next.id).then(() => document.getElementById(`${id}-${next.id}`)?.focus());
	}
</script>

<div
	role="tablist"
	aria-label={label}
	tabindex="-1"
	class={["flex w-fit flex-wrap gap-1 rounded-full bg-muted p-1", className]}
	{onkeydown}
>
	{#each items as t (t.id)}
		{@const selected = t.id === value}
		<button
			type="button"
			role="tab"
			id="{id}-{t.id}"
			aria-selected={selected}
			aria-controls={controls}
			tabindex={selected ? 0 : -1}
			class={[
				"h-8 rounded-full border px-3 text-sm whitespace-nowrap outline-none focus-visible:ring-3 focus-visible:ring-ring/50",
				selected
					? "surface-item glass-rim text-foreground"
					: "border-transparent text-muted-foreground hover:bg-hover hover:text-foreground",
			]}
			onclick={() => pick(t.id)}
		>
			{t.label}
		</button>
	{/each}
</div>
