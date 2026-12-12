// Where a character of a field sits on screen, for lists that open at the caret ("/" in a field).

/** The field's styles that decide where its text falls. */
const COPIED = [
	"fontFamily",
	"fontSize",
	"fontWeight",
	"fontStyle",
	"fontVariant",
	"fontStretch",
	"fontFeatureSettings",
	"fontVariationSettings",
	"letterSpacing",
	"wordSpacing",
	"lineHeight",
	"textTransform",
	"textIndent",
	"tabSize",
	"paddingTop",
	"paddingRight",
	"paddingBottom",
	"paddingLeft",
	"borderTopWidth",
	"borderRightWidth",
	"borderBottomWidth",
	"borderLeftWidth",
] as const;

/**
 * Character `index` of `el`'s text on screen: a zero-wide rect as tall as its line. Measured on a
 * hidden copy of the field (same font, padding, width and wrapping) holding the text before it,
 * then moved by how far the field is scrolled. In a one-line field the rect is the field's height.
 */
export function caretRect(el: HTMLInputElement | HTMLTextAreaElement, index: number): DOMRect {
	const box = el.getBoundingClientRect();
	const style = getComputedStyle(el);
	const area = el instanceof HTMLTextAreaElement;
	const copy = document.createElement("div");
	for (const p of COPIED) copy.style[p] = style[p];
	Object.assign(copy.style, {
		position: "fixed",
		left: `${box.left}px`,
		top: `${box.top}px`,
		boxSizing: "border-box",
		// The field's inner width: a textarea's scroll bar takes room from its text.
		width: `${el.clientWidth + parseFloat(style.borderLeftWidth) + parseFloat(style.borderRightWidth)}px`,
		borderStyle: "solid",
		borderColor: "transparent",
		visibility: "hidden",
		overflow: "hidden",
		whiteSpace: area ? "pre-wrap" : "pre",
		overflowWrap: area ? "break-word" : "normal",
	});
	copy.textContent = el.value.slice(0, index);
	const mark = document.createElement("span");
	mark.textContent = el.value[index] && el.value[index] !== "\n" ? el.value[index] : "​";
	copy.append(mark);
	document.body.append(copy);
	const at = mark.getBoundingClientRect();
	copy.remove();
	const x = at.left - el.scrollLeft;
	return area
		? new DOMRect(x, at.top - el.scrollTop, 0, at.height)
		: new DOMRect(x, box.top, 0, box.height);
}
