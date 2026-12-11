<!--
  RecordRows: a list of records that reads like a table. Each RecordRow is a card whose cells line
  up with the other rows' (CSS subgrid); the actions column on the right is added here.
  <RecordRows label="Clients" columns="minmax(0,2fr) minmax(0,1fr)">
    <RecordRow name="Example Ltd" main={{ label: "Edit", icon: Pencil, onclick: open }}>
      <span>Example Ltd</span><span>Germany</span>
    </RecordRow>
  </RecordRows>
-->
<script lang="ts">
	import type { Snippet } from "svelte";

	let {
		label,
		columns,
		children,
	}: {
		/** The list's accessible name, e.g. "Clients". */
		label: string;
		/** CSS grid columns of the cells, without the actions column. */
		columns: string;
		children: Snippet;
	} = $props();
</script>

<ul class="grid gap-x-4 gap-y-2" style:grid-template-columns="{columns} auto" aria-label={label}>
	{@render children()}
</ul>
