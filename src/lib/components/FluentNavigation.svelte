<script lang="ts">
	/**
	 * Fluent 2 NavigationView 三栏布局：
	 *   ┌ 导航栏（图标 + 文字 + 选中指示条）┬ 内容列表 ┬ 详情面板 ┐
	 * 这是 Fluent 2 与 Spectrum 2 的本质区别：Spectrum 是方角密集表格，
	 * Fluent 是分栏导航 + 内容区 + 可折叠详情，不是另一种列表皮肤。
	 *
	 * 事件语义与 BuildList 完全一致（Ctrl 多选 / Shift 连选 / 双击 / 右键）。
	 */
	import type { Build, BuildRow, MenuIcon, Tab } from '$lib/types';
	import { formatDateWithTime } from '$lib/format';
	import { intlLocale, locale, makeTranslator } from '$lib/i18n';
	import { settings } from '$lib/stores';
	import { resolveRowSelection } from '$lib/list-selection';
	import DetailPanel from './DetailPanel.svelte';
	import MenuGlyph from './MenuGlyph.svelte';
	import NetworkIcon from './NetworkIcon.svelte';

	let {
		rows = [],
		mode = 'library',
		selected = new Set<string>(),
		navItems = [],
		activeNav = '',
		focusBuild = null,
		detailOpen = true,
		onNav = () => {},
		onFocus = () => {},
		onSelect = () => {},
		onAction = () => {},
		onUpdate = () => {},
		onContextMenu = () => {},
		onDefault = () => {},
		onToggleDetail = () => {},
		emptyText = 'Nothing to show yet',
		onReload = null
	}: {
		rows?: BuildRow[];
		mode?: Tab;
		selected?: Set<string>;
		navItems?: Array<{ id: string; label: string; icon?: MenuIcon; count?: number }>;
		activeNav?: string;
		focusBuild?: Build | null;
		detailOpen?: boolean;
		onNav?: (id: string) => void;
		onFocus?: (id: string) => void;
		onSelect?: (ids: Set<string>) => void;
		onAction?: (build: Build) => void;
		onUpdate?: (build: Build) => void;
		onContextMenu?: (build: Build, event: MouseEvent) => void;
		onDefault?: (build: Build, openLast?: boolean) => void;
		onToggleDetail?: () => void;
		emptyText?: string;
		onReload?: (() => void) | null;
	} = $props();

	const tr = $derived(makeTranslator($locale));
	const showUpdate = $derived(($settings?.show_update_button ?? true) !== false);
	function updateOf(build: Build): string | null | undefined {
		return showUpdate ? build.update_build_id : null;
	}
	function actionLabel(action: string): string {
		return action === 'download'
			? tr('action.download')
			: action === 'running'
				? tr('action.running')
				: tr('action.launch');
	}
	function dateText(build: Build): string {
		return formatDateWithTime(build.release_date, intlLocale($locale));
	}
	function branchText(build: Build): string {
		return build.label ?? build.branch;
	}

	let anchor: string | null = null;
	function handleClick(row: BuildRow, event: MouseEvent): void {
		onFocus(row.build.id);
		const result = resolveRowSelection(row, event, rows, selected, anchor, mode);
		onSelect(result.next);
		anchor = result.anchor;
	}
</script>

<div class="flex min-h-0 flex-1 overflow-hidden">
	<!-- 左：Fluent NavigationView 侧栏 -->
	<nav
		class="mica-surface flex w-[200px] shrink-0 flex-col gap-0.5 overflow-y-auto border-r border-surface-4 bg-surface-2 p-2"
		aria-label={tr('tab.library')}
	>
		{#each navItems as item (item.id)}
			{@const active = activeNav === item.id}
			<button
				class="relative flex h-9 items-center gap-3 rounded-lg px-3 text-left text-[13px] transition-colors
					{active
					? 'bg-surface-4/70 font-semibold text-ink-1'
					: 'text-ink-2 hover:bg-surface-3/70 hover:text-ink-1'}"
				onclick={() => onNav(item.id)}
			>
				<!-- Fluent 选中指示条：左侧 3px 圆角竖条 -->
				{#if active}
					<span class="absolute inset-y-1.5 left-0 w-[3px] rounded-full bg-accent"></span>
				{/if}
				{#if item.icon}
					<span class="shrink-0 text-ink-2"><MenuGlyph name={item.icon} /></span>
				{/if}
				<span class="min-w-0 flex-1 truncate">{item.label}</span>
				{#if item.count}
					<span class="shrink-0 rounded-full bg-surface-5 px-1.5 text-[10px] font-semibold tabular-nums text-ink-1">
						{item.count}
					</span>
				{/if}
			</button>
		{/each}

		<div class="mt-auto border-t border-surface-4/70 pt-2">
			<button
				class="flex h-9 w-full items-center gap-3 rounded-lg px-3 text-[13px] text-ink-2 transition hover:bg-surface-3/70 hover:text-ink-1"
				onclick={onToggleDetail}
			>
				<span class="shrink-0 text-ink-2">
					<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true">
						<rect x="3" y="4" width="18" height="16" rx="2" />
						<path d="M15 4v16" />
					</svg>
				</span>
				<span class="truncate">{detailOpen ? tr('detail.hide') : tr('detail.show')}</span>
			</button>
		</div>
	</nav>

	<!-- 中：内容列表 -->
	<div class="min-w-0 flex-1 overflow-y-auto bg-surface-1/40 p-3">
		{#if rows.length === 0}
			<div class="flex h-full flex-col items-center justify-center gap-3 px-6 text-center">
				<svg width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" class="text-ink-3" aria-hidden="true">
					<rect x="3" y="4" width="18" height="16" rx="3" />
					<path d="M3 9h18M8 13h8M8 16h5" />
				</svg>
				<p class="max-w-[280px] text-[13px] leading-relaxed text-ink-2">{emptyText}</p>
				{#if onReload}
					<button class="h-8 rounded-lg border border-surface-4 bg-surface-2 px-3 text-[12px] text-ink-1 shadow-sm hover:bg-surface-3" onclick={onReload}>
						{tr('action.reload')}
					</button>
				{/if}
			</div>
		{:else}
			<div class="mx-auto flex max-w-[900px] flex-col gap-1.5">
				{#each rows as row (row.build.id)}
					{@const isSelected = selected.has(row.build.id)}
					<div
						class="relative flex items-center gap-3 overflow-hidden rounded-lg border px-3 py-2 transition-colors
							{isSelected
							? 'border-accent/50 bg-accent/10'
							: 'border-transparent bg-surface-2/70 hover:bg-surface-3/80'}"
						role="button"
						tabindex="0"
						onclick={(event) => handleClick(row, event)}
						oncontextmenu={(event) => {
							event.preventDefault();
							onContextMenu(row.build, event);
						}}
						ondblclick={(event) => onDefault(row.build, event.shiftKey)}
						onkeydown={(event) => event.key === 'Enter' && onDefault(row.build, event.shiftKey)}
					>
								{#if isSelected}
							<span class="absolute inset-y-1.5 left-0 w-[3px] rounded-full bg-accent"></span>
						{/if}
						<!-- 图标独占最左侧区域；版本仍在原信息位置 -->
						<div class="relative flex w-10 shrink-0 items-center justify-center">
							<NetworkIcon size={28} />
						</div>
						<div class="relative flex min-w-0 items-center">
							<div class="min-w-0 flex-[0_0_140px] pl-1">
								<div class="truncate text-[13px] font-semibold tabular-nums text-ink-1" title={row.build.version}>{row.build.version}</div>
								<div class="mt-0.5 truncate text-[11px] text-ink-2">{branchText(row.build)}</div>
							</div>
						</div>
						<div class="relative min-w-0 flex-1 text-[11px] tabular-nums text-ink-2">{dateText(row.build)}</div>
						{#if row.instances > 0}
							<span class="relative flex h-5 min-w-5 shrink-0 items-center justify-center rounded-md bg-accent px-1.5 text-[10px] font-semibold text-accent-ink" title={tr('action.runningInstances')}>
								{row.instances}
							</span>
						{/if}
						<div class="relative flex shrink-0 items-center gap-1.5">
							<button
								class="h-7 rounded-lg bg-success px-3 text-[12px] font-medium text-white shadow-sm transition hover:brightness-110"
								onclick={(event) => { event.stopPropagation(); onAction(row.build); }}
							>
								{actionLabel(row.action)}
							</button>
							{#if updateOf(row.build)}
								<button
									class="flex h-7 w-7 items-center justify-center rounded-lg bg-info/20 text-info transition hover:bg-info/40"
									title={tr('action.update')}
									onclick={(event) => { event.stopPropagation(); onUpdate(row.build); }}
								>
									<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
										<path d="M12 19V5M5 12l7-7 7 7" />
									</svg>
								</button>
							{/if}
						</div>
					</div>
				{/each}
			</div>
		{/if}
	</div>

	<!-- 右：Fluent 详情面板（可折叠） -->
	{#if detailOpen}
		<div class="w-[280px] shrink-0 border-l border-surface-4 bg-surface-2/70 backdrop-blur-xl">
			<DetailPanel
				build={focusBuild}
				selectedCount={selected.size}
				onLaunch={onAction}
				onClose={onToggleDetail}
			/>
		</div>
	{/if}
</div>
