<!--
  ButtonGroup: related buttons as one button, like the back and forward pair in the top bar. The
  group has the single button's look (the tab glass, `tab` in app.css) and height (36 px); its
  buttons are its parts: no surface of their own, each highlights its whole part on hover, to the
  pill's outer edge (clipped to its round ends, over its glass rim), with a short divider between parts that stops short of the edges. The divider
  sits on the boundary and fades while a neighbour is lit, so the highlight meets it seamlessly. `label` names
  the group for screen readers; `ref` is its element, e.g. to open a menu under the whole group.
  Put tertiary icon Buttons inside.
  <ButtonGroup label="History">
    <Button icon variant="tertiary" aria-label="Back"><ChevronLeft /></Button>
    <Button icon variant="tertiary" aria-label="Forward"><ChevronRight /></Button>
  </ButtonGroup>
-->
<script lang="ts">
	import type { Snippet } from "svelte";

	let {
		label,
		ref = $bindable(null),
		class: className = "",
		children,
	}: { label: string; ref?: HTMLElement | null; class?: string; children: Snippet } = $props();
</script>

<div
	bind:this={ref}
	role="group"
	aria-label={label}
	class={[
		// The tab look with no border: the glass rim (an overlay) draws the edge, and the parts reach
		// the outer edge. A border, even a transparent one, would leave a 1 px band all round that
		// the highlight can't cover (the clip is inside it).
		"tab inline-flex h-9 items-stretch overflow-hidden rounded-full border-0",
		// Parts fill the pill edge to edge, and so does their highlight: no border of their own and
		// a fill under all of it (a Button's transparent border and padding-box fill would leave a
		// 1 px gap on every side). A focus ring is drawn inside, where the clip keeps it.
		// Above the rim: at rest a part is clear and the rim shows; lit, its fill covers the rim too.
		"[&>*]:relative [&>*]:z-[1] [&>*]:h-full [&>*]:rounded-none [&>*]:border-0 [&>*]:bg-clip-border [&>*]:focus-visible:ring-inset",
		// The divider: 1 px centred on the boundary (half over each part), 8 px short of the top and
		// bottom. It fades as either neighbour lights up, so the highlight runs to the boundary
		// with no gap.
		"[&>*+*]:before:absolute [&>*+*]:before:inset-y-2 [&>*+*]:before:left-0 [&>*+*]:before:w-px [&>*+*]:before:-translate-x-1/2 [&>*+*]:before:bg-border [&>*+*]:before:transition-opacity [&>*+*]:before:content-['']",
		"[&>*:hover+*]:before:opacity-0 [&>*+*:hover]:before:opacity-0 [&>*:focus-visible+*]:before:opacity-0 [&>*+*:focus-visible]:before:opacity-0",
		// And while a part's menu is open (lit as on hover).
		"[&>[aria-expanded=true]+*]:before:opacity-0 [&>*+[aria-expanded=true]]:before:opacity-0",
		className,
	]}
>
	{@render children()}
</div>
