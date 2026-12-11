<!--
  MorphText: a label (and optional icon) that morphs when it changes. Its width stretches or
  shrinks to the new label while the old and new words cross-fade at once, with a light blur. Inside a Button
  the button itself stays: its background follows the width, only the words change.
  Reduced motion: a plain swap.
  <Button><MorphText text={label} icon={Plus} /></Button>
-->
<script lang="ts">
	import type { Component } from "svelte";
	import { cubicOut } from "svelte/easing";

	let { text, icon }: { text: string; icon?: Component } = $props();

	let width = $state<number | null>(null);
	const still = () =>
		typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

	/** The newest label's width becomes the box's width, which the button's background follows. */
	function measure(el: HTMLElement) {
		width = el.offsetWidth;
		if (typeof ResizeObserver === "undefined") return;
		const observer = new ResizeObserver(() => (width = el.offsetWidth));
		observer.observe(el);
		return () => observer.disconnect();
	}

	// Quiet on purpose: a quick overlap, a hint of blur, nothing that pulls the eye.
	const blur = (t: number) => `opacity: ${t}; filter: blur(${((1 - t) * 1.5).toFixed(2)}px)`;
	function appear(node: Element) {
		return still() || !node ? { duration: 0 } : { duration: 140, easing: cubicOut, css: blur };
	}
	function vanish(node: Element) {
		// The old words leave the button's name at once; only the new ones are read.
		node.setAttribute("aria-hidden", "true");
		return still() ? { duration: 0 } : { duration: 140, easing: cubicOut, css: blur };
	}
	const key = $derived(`${text} ${icon?.name ?? ""}`);
</script>

<span
	class={[
		"inline-grid grid-cols-[100%] items-center justify-items-center overflow-hidden",
		!still() && "transition-[width] duration-150 ease-out",
	]}
	style:width={width === null ? undefined : `${width}px`}
>
	{#key key}
		<span
			class="col-start-1 row-start-1 inline-flex items-center gap-1.5 whitespace-nowrap"
			{@attach measure}
			in:appear
			out:vanish
		>
			{#if icon}{@const Icon = icon}<Icon aria-hidden="true" />{/if}{text}
		</span>
	{/key}
</span>
