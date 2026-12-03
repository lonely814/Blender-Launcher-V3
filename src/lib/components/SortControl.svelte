<script lang="ts">
	import { locale, makeTranslator } from '$lib/i18n';

	type SortKey = 'version' | 'branch' | 'date';

	let {
		sortKey = 'date',
		sortAsc = false,
		onSort = () => {}
	}: {
		sortKey?: SortKey;
		sortAsc?: boolean;
		onSort?: (key: SortKey) => void;
	} = $props();

	const tr = $derived(makeTranslator($locale));
	const keys: SortKey[] = ['date', 'version', 'branch'];

	function label(key: SortKey): string {
		return key === 'date' ? tr('sort.date') : key === 'version' ? tr('sort.version') : tr('sort.branch');
	}
</script>

<div class="flex shrink-0 items-center gap-1.5 px-3 py-1.5 text-[11px] text-ink-3">
	<span>{tr('sort.label')}</span>
	{#each keys as key (key)}
		<button
			type="button"
			class="flex items-center gap-0.5 rounded-sm2 border px-2 py-0.5 transition-colors {sortKey === key
				? 'border-accent/60 bg-accent/15 text-ink-1'
				: 'border-surface-4 bg-surface-2 text-ink-3 hover:text-ink-1'}"
			title={label(key)}
			onclick={() => onSort(key)}
		>
			{label(key)}
			{#if sortKey === key}
				<span class="text-accent">{sortAsc ? '▲' : '▼'}</span>
			{/if}
		</button>
	{/each}
	<span class="tabular-nums">{sortAsc ? tr('sort.asc') : tr('sort.desc')}</span>
</div>
