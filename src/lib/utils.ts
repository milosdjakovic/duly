import { createCn } from "cn/config";

// Class merging for the vendor components. It must know our token names (tokens.css, app.css
// @theme): otherwise `rounded-field` doesn't replace a vendor's `rounded-md`, both stay, and the
// vendor's wins.
export const cn = createCn({
	extend: {
		theme: {
			radius: ["field", "pane", "menu-item"],
			spacing: ["control", "menu"],
		},
	},
});

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChild<T> = T extends { child?: any } ? Omit<T, "child"> : T;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChildren<T> = T extends { children?: any } ? Omit<T, "children"> : T;
export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;
export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };
