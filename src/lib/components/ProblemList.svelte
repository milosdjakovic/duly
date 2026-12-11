<!-- ProblemList: files in the vault the app can't read (SETUP-10). Renders nothing if there are none. -->
<script lang="ts">
	import type { Problem } from "$lib/api";

	let { problems }: { problems: Problem[] } = $props();
</script>

{#if problems.length}
	<section
		aria-labelledby="problems-title"
		class="flex flex-col gap-2 rounded-md border border-border bg-muted p-4 text-sm"
	>
		<h2 id="problems-title" class="font-semibold">
			{problems.length}
			{problems.length === 1 ? "file can't" : "files can't"} be read
		</h2>
		<p class="text-muted-foreground">
			The app doesn't change these files and leaves them out until they're fixed. Fix the text in an
			editor (or ask an agent) and open the vault again.
		</p>
		<ul class="flex flex-col gap-1">
			{#each problems as p (p.path)}
				<li>
					<span class="font-mono text-xs">{p.path}{p.line ? `, line ${p.line}` : ""}</span>: {p.message}
				</li>
			{/each}
		</ul>
	</section>
{/if}
