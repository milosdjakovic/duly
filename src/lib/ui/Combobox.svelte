<!--
  Combobox: pick from a long list by typing, e.g. countries or currencies. With `allowCustom`,
  whatever was typed can be used too (suggestions, not a wall). Vendor: shadcn-svelte popover +
  command (Bits UI) + label.
  <Combobox label="Country" items={countries} bind:value={country} placeholder="Choose a country" />
  <Combobox label="Label" items={suggestions} bind:value={label} allowCustom />
  Long lists stay quick: it filters by itself and renders the matches a page at a time as the list
  scrolls.
-->
<script lang="ts" module>
	export type ComboboxItem = { value: string; label: string; hint?: string };
</script>

<script lang="ts">
	import { ChevronsUpDown } from "@lucide/svelte";
	import { EDGE_GAP } from "./floating";
	import * as Popover from "./vendor/popover/index.js";
	import * as Command from "./vendor/command/index.js";
	import Field, { describedBy } from "./Field.svelte";

	let {
		items,
		value = $bindable(""),
		label,
		description,
		error,
		placeholder = "Choose",
		searchPlaceholder = "Search",
		empty = "No match.",
		allowCustom = false,
		disabled = false,
		onchange,
		id: idProp,
		class: className = "",
		"aria-label": ariaLabel,
	}: {
		items: ComboboxItem[];
		value?: string;
		label?: string;
		/** Help under the field (an error replaces it). */
		description?: string;
		error?: string;
		placeholder?: string;
		searchPlaceholder?: string;
		empty?: string;
		allowCustom?: boolean;
		disabled?: boolean;
		onchange?: (value: string) => void;
		id?: string;
		class?: string;
		"aria-label"?: string;
	} = $props();

	/** Items rendered at first, and added each time the list scrolls near its end. */
	const PAGE = 40;

	const uid = $props.id();
	const id = $derived(idProp ?? uid);
	let open = $state(false);
	let search = $state("");
	let limit = $state(PAGE);

	const shown = $derived(items.find((i) => i.value === value)?.label ?? value);
	const typed = $derived(search.trim());
	const offerTyped = $derived(
		allowCustom &&
			typed !== "" &&
			!items.some((i) => i.label.toLowerCase() === typed.toLowerCase()),
	);
	// Our own filter (the library's scores every item on each key, slow for 300 currencies):
	// items whose label, value or hint starts with what was typed come first, then any containing it.
	const matches = $derived.by(() => {
		const q = typed.toLowerCase();
		if (!q) return items;
		const first: ComboboxItem[] = [];
		const rest: ComboboxItem[] = [];
		for (const item of items) {
			const words = [item.label, item.value, item.hint ?? ""].map((w) => w.toLowerCase());
			if (words.some((w) => w.startsWith(q))) first.push(item);
			else if (words.some((w) => w.includes(q))) rest.push(item);
		}
		return [...first, ...rest];
	});
	const visible = $derived(matches.slice(0, limit));

	$effect(() => {
		void typed;
		limit = PAGE;
	});

	function more(e: Event) {
		const list = e.currentTarget as HTMLElement;
		if (list.scrollTop + list.clientHeight > list.scrollHeight - 120 && limit < matches.length)
			limit += PAGE;
	}

	function pick(v: string) {
		value = v;
		onchange?.(v);
		open = false;
		search = "";
	}
</script>

<Field {id} {label} {description} {error} class={className}>
	<Popover.Root bind:open>
		<Popover.Trigger
			{id}
			{disabled}
			aria-label={ariaLabel}
			aria-describedby={describedBy(id, description, error)}
			class="flex min-h-9 w-full items-center justify-between gap-2 py-1.5 rounded-field border border-transparent bg-control pr-2.25 pl-control text-left text-sm outline-none hover:bg-control-hover focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50"
		>
			<span
				class={["min-w-0 flex-1 text-left whitespace-normal", !shown && "text-muted-foreground"]}
			>
				{shown || placeholder}
			</span>
			<ChevronsUpDown class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
		</Popover.Trigger>
		<Popover.Content
			class="w-(--bits-popover-anchor-width) min-w-56 p-0"
			align="start"
			collisionPadding={EDGE_GAP}
		>
			<Command.Root shouldFilter={false}>
				<Command.Input placeholder={searchPlaceholder} autocomplete="off" bind:value={search} />
				{#if visible.length || offerTyped}
					<Command.List onscroll={more}>
						{#if offerTyped}
							<Command.Item value="__typed__" onSelect={() => pick(typed)}>
								Use “{typed}”
							</Command.Item>
						{/if}
						{#each visible as item (item.value)}
							<Command.Item
								value={item.value}
								data-checked={item.value === value}
								onSelect={() => pick(item.value)}
							>
								<span class="min-w-0 whitespace-normal">{item.label}</span>
								{#if item.hint}<span class="ml-auto text-xs text-muted-foreground">
										{item.hint}
									</span>{/if}
							</Command.Item>
						{/each}
					</Command.List>
				{:else}
					<p class="py-4 text-center text-sm text-muted-foreground">{empty}</p>
				{/if}
			</Command.Root>
		</Popover.Content>
	</Popover.Root>
</Field>
