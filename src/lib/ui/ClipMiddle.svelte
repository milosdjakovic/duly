<!--
  ClipMiddle: one line of text that, when too long for its box, keeps its start and its end and
  fades out the middle, as Finder does, but with no "…" (no-ellipsis rule): the end often holds
  what tells similar names apart (a number, a date, "LTD"). The whole text stays in the page, so
  it is read out in full, and shows on hover. Use it where a name may be long in a narrow box.
  <ClipMiddle text="EX-36/2026 EXAMPLE TECHNOLOGIES LTD" />
-->
<script module lang="ts">
	/** The end kept whole: the last words, up to `most` characters (the last `most` characters
	 *  of one long word). */
	export function splitEnd(text: string, most = 16): [string, string] {
		if (text.length <= most) return ["", text];
		let cut = text.length;
		for (let i = text.length - 1; i > 0; i--) {
			if (text[i - 1] !== " ") continue;
			if (text.length - i > most) break;
			cut = i;
		}
		if (cut === text.length) cut = text.length - most;
		return [text.slice(0, cut), text.slice(cut)];
	}
</script>

<script lang="ts">
	let { text, class: className = "" }: { text: string; class?: string } = $props();

	const parts = $derived(splitEnd(text));
	const space = " ";
	let head = $state<HTMLElement | null>(null);
	let clipped = $state(false);
	$effect(() => {
		const el = head;
		if (!el) return;
		const measure = () => (clipped = el.scrollWidth > el.clientWidth + 1);
		measure();
		const seen = new ResizeObserver(measure);
		seen.observe(el);
		return () => seen.disconnect();
	});
</script>

<!-- The space between start and end is a text of its own, so the name reads as one (a flex box
     doesn't draw it; the end's margin does). Short text is one piece. -->
<span class={["flex min-w-0", className]} title={text} data-clipped={clipped || undefined}>
	{#if parts[0]}<span
			bind:this={head}
			class={[
				"min-w-0 overflow-hidden whitespace-pre",
				clipped && "[mask-image:linear-gradient(to_right,black_calc(100%-1.5rem),transparent)]",
			]}>{parts[0].trimEnd()}</span
		>{#if parts[0].endsWith(" ")}{space}{/if}{/if}<span
		class={["shrink-0 whitespace-pre", parts[0].endsWith(" ") && "ms-[0.25em]"]}>{parts[1]}</span
	>
</span>
