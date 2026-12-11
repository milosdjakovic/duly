// Browser APIs jsdom doesn't have, used by Bits UI (lists that scroll the active item into view).
if (!Element.prototype.scrollIntoView) Element.prototype.scrollIntoView = () => {};
// Tooltips measure their trigger (floating-ui watches its size).
if (!("ResizeObserver" in globalThis)) {
	globalThis.ResizeObserver = class {
		observe() {}
		unobserve() {}
		disconnect() {}
	};
}
// Svelte transitions run through the Web Animations API; jsdom has none, so they finish at once.
if (!Element.prototype.animate) {
	Element.prototype.animate = function () {
		const animation = {
			onfinish: null as null | (() => void),
			oncancel: null,
			cancel() {},
			finish() {},
			currentTime: 0,
			playState: "finished",
			finished: Promise.resolve(),
		};
		queueMicrotask(() => animation.onfinish?.());
		return animation as unknown as Animation;
	};
}
