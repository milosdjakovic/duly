---
name: add-ui-component
description: Use when adding or changing a component in the $lib/ui layer (wrapping a shadcn-svelte / Bits UI component behind our own API). Use whenever a screen needs a UI component that $lib/ui doesn't export yet.
---
# Add a UI component

1. Check `src/lib/ui/index.ts`. If something close exists, extend it instead.
2. Add the vendor part: `pnpm dlx shadcn-svelte@latest add <name>` with output in `src/lib/ui/vendor/`.
   Don't edit vendor files except for styling; record any edit in `src/lib/ui/vendor/CHANGES.md`.
3. Write `src/lib/ui/<Name>.svelte` with **our** API:
   - props in app terms (`items`, `value` bindable, `placeholder`, `disabled`, `onchange`), plus `class`
     and standard HTML attributes. No vendor-specific props or compound parts in the API.
   - styling only via tokens (`tokens.css`) and Tailwind classes using them.
   - usable as a single tag for the common case; a snippet prop for the rare custom case.
4. Export it from `src/lib/ui/index.ts`.
   Show it in the UI showcase (`src/routes/showcase/+page.svelte`, `pnpm showcase`) with its
   variants and states, as an entry under its atomic design level (Brad Frost's *Atomic Design*,
   chapter 2) in `levels`: an **atom** is one control or mark (Button, Checkbox, Keys); a
   **molecule** is a few atoms working as one (a labelled field, a button and its menu); an
   **organism** is a larger part of a screen built from them (the command palette, a dialog,
   record rows). Build up from the levels below: a molecule uses atoms, not raw elements.
   `src/lib/showcase-complete.test.ts` fails on a component missing from the page or its levels.
   Look at it open, in both themes: `node scripts/showcase-shot.mjs out.png --theme both
   --click "Its button"` screenshots the showcase after steps.
5. Add a short usage example to the component's top comment and a test (vitest + testing-library)
   for its props and events.
6. Simple components (Button, Input, Checkbox) may be the shadcn file itself in `src/lib/ui/`, edited in place.
7. Run `pnpm run lint` to confirm no vendor import leaked outside `src/lib/ui/`.
