<!--
  CommandPalette: a search field that opens into a list of things to open or do (⌘K). Closed, it
  is a Search button with the bar's glass. Open, the button becomes the field and grows on a
  spring (`ease-spring`), casting the wider `--palette-shadow` as its results do, and the results
  drop down below it, as wide as it and 4 px away, like every dropdown. Where it sits is the
  caller's: the app's moves it down over the content while it's open (`active`). The caller ranks the items (`groups`, already filtered for `query`); the palette shows
  them under their headings, starts on the first, moves with the arrows, picks with Enter or a
  click. Esc, a click outside or Tab away close it; Esc gives the focus back, a pick leaves it to
  what the pick opens. Each item: a label, an icon, a hint (its section) and a shortcut.
  <CommandPalette bind:open bind:query label="Go to or do" placeholder="Search" {groups}
    empty="Nothing matches." onselect={(item) => run(item.id)} />
-->
<script lang="ts" module>
	import type { Component } from "svelte";
	export type PaletteItem = {
		id: string;
		label: string;
		/** Shown at the end, quieter: the record's section, or what an action does. */
		hint?: string;
		icon?: Component;
		/** Its keyboard shortcut, e.g. "⌘[". */
		shortcut?: string;
	};
	export type PaletteGroup = { heading: string; items: PaletteItem[] };
</script>

<script lang="ts">
	import { tick, untrack } from "svelte";
	import { Command as CommandPrimitive } from "bits-ui";
	import { Search } from "@lucide/svelte";
	import * as Command from "./vendor/command/index.js";
	import Button from "./Button.svelte";
	import Keys from "./Keys.svelte";

	let {
		open = $bindable(false),
		query = $bindable(""),
		active = $bindable(false),
		label,
		placeholder,
		trigger = "Search",
		shortcut,
		groups,
		empty = "Nothing matches.",
		onselect,
	}: {
		open?: boolean;
		query?: string;
		/** Open or still closing: what's around it stays out of the way until it's done. */
		active?: boolean;
		/** The field's name for screen readers, e.g. "Go to or do". */
		label: string;
		placeholder: string;
		/** The closed button's text, and the shortcut shown on it. */
		trigger?: string;
		shortcut?: string;
		groups: PaletteGroup[];
		empty?: string;
		onselect: (item: PaletteItem) => void;
	} = $props();

	// The results move with the field, as one: the same 240 ms and easing as its width. Opening, the
	// field grows while the results fade in, zoom from 95 % and slide down from above (and widen
	// with it, being as wide); closing, the field shrinks while they fade and zoom back. The field
	// stays a field (inert) until the fade ends (`closing`), then is the Search button again; the
	// fade keeps its end state (app.css), so the results never show again in between.
	let closing = $state(false);
	$effect.pre(() => {
		active = open || closing;
	});
	// The closing ends when the results' fade does (`animationend`), not on a timer that a busy
	// moment (what a pick opens) would make late; the timer is only there if no fade runs at all.
	let shownBefore = false;
	let fallback: ReturnType<typeof setTimeout> | undefined;
	function closed() {
		clearTimeout(fallback);
		// Closed for good: the next opening starts empty. Not earlier, or the typed text and the
		// results would change while they fade.
		if (closing && !open) query = "";
		closing = false;
	}
	$effect.pre(() => {
		const now = open;
		untrack(() => {
			if (shownBefore && !now) {
				closing = true;
				clearTimeout(fallback);
				fallback = setTimeout(closed, 450);
			}
			if (now) closed();
			shownBefore = now;
		});
	});

	// One text that morphs: the button's word stays where it was, and what the field adds (the
	// rest of the placeholder) fades in as it grows, while the shortcut fades out; closing, the
	// reverse, so turning back into the button changes nothing on screen.
	const hint = $derived(
		placeholder.startsWith(trigger) ? placeholder.slice(trigger.length).trim() : placeholder,
	);
	const keepsWord = $derived(placeholder.startsWith(trigger));
	const phase = $derived(open ? "open" : "closed");
	const fadeIn =
		"duration-240 ease-slide data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=closed]:animate-out data-[state=closed]:fade-out-0";
	const fadeOut =
		"duration-240 ease-slide data-[state=open]:animate-out data-[state=open]:fade-out-0 data-[state=closed]:animate-in data-[state=closed]:fade-in-0";
	// The button's black word and icon becoming the field's grey placeholder: from black as the
	// field appears (`from-ink`), to black again as it closes, never a jump.
	// Closing also fades the word back in if typing had hidden it (open, it hides at once).
	const ink = $derived([
		"from-ink duration-300 ease-out",
		open ? "transition-colors text-muted-foreground" : "transition-[color,opacity] text-foreground",
	]);

	let box = $state<HTMLElement | null>(null);
	let input = $state<HTMLInputElement | null>(null);

	// The highlighted item: the first again when the query changes, or when the highlighted one is
	// no longer listed; otherwise it stays where the arrows put it, even as late results arrive
	// (a slow list mustn't move it just before Enter).
	const ids = $derived(groups.flatMap((g) => g.items.map((i) => i.id)));
	let selected = $state("");
	let seenQuery: string | null = null;
	$effect.pre(() => {
		const q = query;
		const shown = ids;
		untrack(() => {
			if (q !== seenQuery || !shown.includes(selected)) selected = shown[0] ?? "";
			seenQuery = q;
		});
	});

	// Opening: remember what had the focus (for Esc), then put it in the field.
	// Recorded before the DOM changes (the Search button turning into the field); the button
	// itself, or nothing (the body), means "the Search button" again.
	let before: HTMLElement | null = null;
	$effect.pre(() => {
		if (!open) return;
		untrack(() => {
			const active = document.activeElement;
			before =
				active instanceof HTMLElement && active !== document.body && !box?.contains(active)
					? active
					: null;
		});
	});
	$effect(() => {
		if (open) tick().then(() => input?.focus());
	});

	// Closing without a pick (Esc, ⌘K again, a click outside the caller handles): the focus goes
	// back to what had it before, outside the palette, or nowhere; never to the Search button,
	// which would then wear a focus ring as if the field were still active.
	let picking = false; // true: this close leaves the focus alone (a pick, or a click elsewhere)
	let wasOpen = false;
	$effect(() => {
		const now = open;
		untrack(() => {
			if (wasOpen && !now && !picking) {
				const target = before?.isConnected ? before : null;
				tick().then(() => {
					if (target) target.focus();
					else if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
				});
			}
			wasOpen = now;
			picking = false;
		});
	});

	/** Closes; the focus goes back as above unless `stay` (a click or Tab elsewhere chose it). */
	function close(stay = false) {
		if (!open) return;
		// What was clicked or tabbed to keeps the focus: no restoring.
		picking = stay;
		open = false;
	}

	function pick(item: PaletteItem) {
		// Let go of the focus first: the opened form's `autofocus` only acts when nothing has it.
		input?.blur();
		picking = true;
		open = false;
		onselect(item);
	}

	function onkeydown(e: KeyboardEvent) {
		if (e.key !== "Escape") return;
		e.preventDefault();
		e.stopPropagation();
		close();
	}
	// A click outside closes, leaving the focus to what was clicked.
	function onwindowpointerdown(e: PointerEvent) {
		if (open && box && !box.contains(e.target as Node)) close(true);
	}
	// Tab away closes too.
	function onfocusout(e: FocusEvent) {
		const to = e.relatedTarget as Node | null;
		if (open && to && box && !box.contains(to)) close(true);
	}
</script>

<svelte:window onpointerdown={onwindowpointerdown} />

<div
	bind:this={box}
	data-palette
	class={[
		// As tall as the field wherever it sits (a stretching flex row would move the results down).
		"relative h-fit transition-[width] duration-380 ease-spring",
		// Shrinks as soon as it closes, with the results, not after them.
		open ? "w-[min(36rem,calc(100vw-10rem))]" : "w-64",
	]}
	{onfocusout}
>
	{#if !open && !closing}
		<!-- The glass of the bar's other controls, its word and icon black; opened, they ease to
		     the field's placeholder grey (`ink`), and back to black as it closes. -->
		<Button
			class="w-full text-foreground"
			title={shortcut ? `${placeholder}, ${shortcut}` : placeholder}
			onclick={() => (open = true)}
		>
			<Search />{trigger}{#if shortcut}<Keys {shortcut} class="ml-auto" />{/if}
		</Button>
	{:else}
		<Command.Root
			shouldFilter={false}
			{label}
			bind:value={selected}
			class="gap-0 overflow-visible rounded-none bg-transparent p-0"
			{onkeydown}
			inert={!open}
		>
			<!-- The button's own shape and glass, now a field: the icon stays where it was. -->
			<!-- Open, it casts the palette's wider shadow (as its results do), easing in and out. -->
			<div
				class={[
					"tab flex h-9 items-center gap-2 rounded-full border-transparent pr-3 pl-2.25",
					"transition-shadow duration-380 ease-slide",
					open && "[--lift:var(--palette-shadow)]",
				]}
			>
				<Search class={["size-4 shrink-0", ink]} aria-hidden="true" />
				<div class="relative flex h-full min-w-0 flex-1 items-center">
					<!-- A search, not a login: the browser's password and form filling stays away. The
					     placeholder is for screen readers; the morphing text below draws it. -->
					<CommandPrimitive.Input
						autocomplete="off"
						bind:ref={input}
						{placeholder}
						bind:value={query}
						class={[
							"h-full w-full min-w-0 bg-transparent text-sm outline-none placeholder:text-transparent",
							"transition-opacity duration-240 ease-slide",
							!open && "opacity-0",
						]}
					/>
					<span
						data-morph
						aria-hidden="true"
						class="pointer-events-none absolute inset-y-0 left-0 flex items-center gap-1 overflow-hidden text-sm whitespace-nowrap text-muted-foreground"
					>
						{#if keepsWord}
							<!-- Hidden at once while typing, like a placeholder; back as the typed text fades. -->
							<span class={[ink, query && open && "opacity-0"]}>
								{trigger}
							</span>
						{:else}
							<span data-state={phase} class={["absolute", fadeOut]}>{trigger}</span>
						{/if}
						<span data-state={phase} class={[fadeIn, query && open && "invisible"]}>{hint}</span>
					</span>
				</div>
				{#if shortcut}
					<span data-state={phase} class={["flex shrink-0", fadeOut]}><Keys {shortcut} /></span>
				{/if}
			</div>
			<div
				data-state={open ? "open" : "closed"}
				onanimationend={(e) => {
					if (!open && e.target === e.currentTarget) closed();
				}}
				class="absolute inset-x-0 top-full origin-top duration-240 ease-slide data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95 data-[state=open]:slide-in-from-top-2 z-50 mt-1 rounded-field glass p-menu text-popover-foreground [--glass-lift:var(--palette-shadow)]"
			>
				{#if groups.some((g) => g.items.length)}
					<Command.List class="max-h-[min(60vh,26rem)]">
						{#each groups as group (group.heading)}
							{#if group.items.length}
								<Command.Group heading={group.heading}>
									{#each group.items as item (item.id)}
										<!-- No check mark (the vendor item's last icon): nothing here is "chosen", and
										     its auto margin would pull the hint off the right edge. -->
										<Command.Item
											value={item.id}
											onSelect={() => pick(item)}
											class="[&>svg:last-child]:hidden"
										>
											{#if item.icon}
												{@const Icon = item.icon}
												<Icon class="size-4 text-muted-foreground" aria-hidden="true" />
											{/if}
											<span class="min-w-0 clip-end whitespace-nowrap">{item.label}</span>
											{#if item.hint}
												<span class="ml-auto shrink-0 text-xs text-muted-foreground">
													{item.hint}
												</span>
											{/if}
											{#if item.shortcut}
												<Keys shortcut={item.shortcut} class={item.hint ? "ml-3" : "ml-auto"} />
											{/if}
										</Command.Item>
									{/each}
								</Command.Group>
							{/if}
						{/each}
					</Command.List>
				{:else}
					<p class="py-6 text-center text-sm text-muted-foreground">{empty}</p>
				{/if}
			</div>
		</Command.Root>
	{/if}
</div>
