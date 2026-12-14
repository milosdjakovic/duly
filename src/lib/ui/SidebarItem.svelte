<!--
  SidebarItem: one section in the sidebar: an icon and a name, the open one drawn as the selected
  tab. In the `rail` (sidebar collapsed to icons) only the icon shows; hovering or focusing it
  grows the item to fit its name (`--fit`, which the shell sets from `onpointerenter` and
  `onfocus`) over the pane, and the name fades in.
  <SidebarItem label="Invoices" icon={FileText} selected onclick={open} />
-->
<script lang="ts">
	import type { Component } from "svelte";

	let {
		label,
		icon: Icon,
		selected = false,
		rail = false,
		onclick,
		onpointerenter,
		onfocus,
	}: {
		label: string;
		icon: Component<{ class?: string; "aria-hidden"?: "true" }>;
		selected?: boolean;
		rail?: boolean;
		onclick: () => void;
		onpointerenter?: (e: PointerEvent) => void;
		onfocus?: (e: FocusEvent) => void;
	} = $props();
</script>

<button
	type="button"
	aria-current={selected ? "page" : undefined}
	aria-label={rail ? label : undefined}
	class={[
		// Same layout in the rail and full: the icon sits where the rail centres it (9 px + 1 px
		// border inside a 36 px item), so it never moves while the width animates.
		"flex h-9 w-full min-w-0 shrink-0 items-center gap-2 overflow-hidden rounded-full border pr-control pl-2.25 text-left text-sm whitespace-nowrap",
		"group focus-visible:ring-2 focus-visible:ring-sidebar-ring focus-visible:outline-none",
		// Rail: hovering (or focusing) an icon grows it to fit its name, floating over the pane.
		// Leaving shrinks it first; the name and the pill fade only after (rail-peek, app.css).
		rail && "rail-peek relative z-20 hover:w-(--fit) focus-visible:w-(--fit)",
		selected
			? "tab"
			: rail
				? "border-transparent text-sidebar-foreground/80 hover:surface-item hover:glass-rim hover:text-foreground"
				: "border-transparent text-sidebar-foreground/80 hover:bg-sidebar-hover",
	]}
	{onclick}
	{onpointerenter}
	{onfocus}
>
	<Icon class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
	<span
		class={[
			"min-w-0 clip-end transition-opacity duration-100 ease-out",
			// Hidden in the rail, but only once the width has finished shrinking (collapsing
			// the sidebar, or leaving a grown item); shown at once.
			rail &&
				"opacity-0 delay-240 group-hover:opacity-100 group-hover:delay-0 group-focus-visible:opacity-100 group-focus-visible:delay-0",
		]}
		aria-hidden={rail ? "true" : undefined}
	>
		{label}
	</span>
</button>
