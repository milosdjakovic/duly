<!-- Test harness: two RecordRows, one with a single extra action and one with a menu. -->
<script lang="ts">
	import { Pencil } from "@lucide/svelte";
	import RecordRow from "../RecordRow.svelte";
	import RecordRows from "../RecordRows.svelte";

	let { edit, reveal, invoice }: { edit: () => void; reveal: () => void; invoice: () => void } =
		$props();
</script>

<RecordRows label="Clients" columns="minmax(0,2fr) minmax(0,1fr)">
	<RecordRow
		name="Example Ltd"
		main={{ label: "Edit", icon: Pencil, onclick: edit }}
		more={[{ label: "Show in Finder", onselect: reveal }]}
	>
		<span>Example Ltd</span><span>Germany</span>
	</RecordRow>
	<RecordRow
		name="Other Co"
		main={{ label: "Edit", icon: Pencil, onclick: edit }}
		more={[
			{ label: "New invoice", onselect: invoice },
			{ label: "Show in Finder", onselect: reveal },
		]}
	>
		<span>Other Co</span><span>France</span>
	</RecordRow>
</RecordRows>
