<script lang="ts">
	/**
	 * Adobe Spectrum 2 布局：语义化色彩令牌、分层深度、精确的信息层级、强焦点态。
	 *
	 * Spectrum 2 的要点（对照 s2.spectrum.adobe.com）：
	 * - 中性灰阶表面 + 单个产品强调色（这里沿用项目 accent，不引入 Adobe 品牌蓝）；
	 * - 分层深度：容器底色 → 分组表面 → 行表面，靠非常轻的边框和 1px 高光区分；
	 * - 计算器般精确的行高与 tabular-nums 数字；
	 * - 强焦点态：focus-visible 用 2px accent 环，键盘操作一眼可见；
	 * - 克制的过渡（150ms ease-out），不做弹性动画。
	 * 与 BuildList 共用 rows / 事件语义；不依赖虚拟滚动。
	 */
	import type { Build, BuildRow, Tab } from '$lib/types';
	import { formatDateWithTime } from '$lib/format';
	import { intlLocale, locale, makeTranslator } from '$lib/i18n';
	import { settings } from '$lib/stores';

	let {
		rows = [],
		mode = 'library',
		selected = new Set<string>(),
		onFocus = () => {},
		onSelect = () => {},
		onAction = () => {},
		onUpdate = () => {},
		onContextMenu = () => {},
		onDefault = () => {},
		emptyText = 'Nothing to show yet',
		onReload = null
	}: {
		rows?: BuildRow[];
		mode?: Tab;
		selected?: Set<string>;
		onFocus?: (id: string) => void;
		onSelect?: (ids: Set<string>) => void;
		onAction?: (build: Build) => void;
		onUpdate?: (build: Build) => void;
		onContextMenu?: (build: Build, event: MouseEvent) => void;
		onDefault?: (build: Build, openLast?: boolean) => void;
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
		if (mode === 'library' && (event.ctrlKey || event.metaKey)) {
			const next = new Set(selected);
			if (next.has(row.build.id)) next.delete(row.build.id);
			else next.add(row.build.id);
			onSelect(next);
			anchor = row.build.id;
			return;
		}
		if (mode === 'library' && event.shiftKey && anchor) {
			const ids = rows.map((r) => r.build.id);
			const from = ids.indexOf(anchor);
			const to = ids.indexOf(row.build.id);
			if (from !== -1 && to !== -1) {
				const [lo, hi] = from < to ? [from, to] : [to, from];
				onSelect(new Set(ids.slice(lo, hi + 1)));
				return;
			}
		}
		onSelect(new Set([row.build.id]));
		anchor = row.build.id;
	}
</script>

<div class="min-h-0 flex-1 overflow-y-auto bg-surface-0/60 p-4">
	{#if rows.length === 0}
		<div class="flex h-full flex-col items-center justify-center gap-3 px-6 text-center">
			<svg
				width="30"
				height="30"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				class="text-ink-3"
				aria-hidden="true"
			>
				<rect x="3" y="4" width="18" height="16" rx="2" />
				<path d="M3 9h18M8 13h8M8 16h5" />
			</svg>
			<p class="max-w-[280px] text-[13px] leading-relaxed text-ink-2">{emptyText}</p>
			{#if onReload}
				<button
					class="h-7 rounded-sm2 border border-accent/60 bg-accent/10 px-3 text-[12px] font-medium text-accent transition hover:bg-accent/20 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
					onclick={onReload}
				>
					{tr('action.reload')}
				</button>
			{/if}
		</div>
	{:else}
		<!-- Spectrum 分组容器：一层表面 + 1px 边框 + 极轻高光，形成分层深度 -->
		<div class="mx-auto max-w-[960px] overflow-hidden rounded-md border border-surface-4 bg-surface-1 shadow-[0_1px_0_rgba(255,255,255,0.04)_inset,0_2px_8px_rgba(0,0,0,0.12)]">
			{#each rows as row, index (row.build.id)}
				{@const isSelected = selected.has(row.build.id)}
				<div
					class="group flex items-center gap-3 border-b border-surface-4/60 px-3 py-2 outline-none transition-colors duration-150 last:border-b-0
						focus-visible:z-10 focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent
						{isSelected
						? 'bg-accent/10'
						: index % 2 === 0
							? 'bg-surface-2 hover:bg-surface-3'
							: 'bg-surface-2/60 hover:bg-surface-3'}"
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
					<!-- 左侧 2px 选中条（Spectrum 的 selection indicator） -->
					<span class="h-6 w-[2px] shrink-0 rounded-full {isSelected ? 'bg-accent' : 'bg-transparent'}"></span>

					<!-- 版本 + 分支 + 时间：精确层级 -->
					<div class="min-w-0 flex-[0_0_150px]">
						<div class="truncate text-[13px] font-semibold tabular-nums text-ink-1" title={row.build.version}>
							{row.build.version}
						</div>
						<div class="mt-0.5 truncate text-[11px] text-ink-3">{branchText(row.build)}</div>
					</div>
					<div class="min-w-0 flex-1 text-[11px] tabular-nums text-ink-2">
						{dateText(row.build)}
					</div>

					<!-- 状态标记 -->
					{#if row.build.is_installed}
						<span class="shrink-0 rounded-sm2 border border-success/40 bg-success/10 px-1.5 py-0.5 text-[10px] font-medium text-success">
							{tr('ext.badgeInstalled')}
						</span>
					{/if}
					{#if row.instances > 0}
						<span
							class="flex h-5 min-w-5 shrink-0 items-center justify-center rounded-sm2 bg-accent px-1.5 text-[10px] font-semibold tabular-nums text-accent-ink"
							title={tr('action.runningInstances')}
						>
							{row.instances}
						</span>
					{/if}

					<!-- 操作：Spectrum 风格方角按钮 + 清晰焦点环 -->
					<div class="flex shrink-0 items-center gap-1.5">
						<button
							class="h-7 rounded-sm2 px-3 text-[12px] font-medium text-white transition-colors duration-150 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent
								{row.action === 'running' ? 'bg-accent' : 'bg-success hover:brightness-110'}"
							onclick={(event) => {
								event.stopPropagation();
								onAction(row.build);
							}}
						>
							{actionLabel(row.action)}
						</button>
						{#if updateOf(row.build)}
							<button
								class="flex h-7 w-7 items-center justify-center rounded-sm2 border border-info/40 bg-info/10 text-info transition-colors hover:bg-info/20 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-accent"
								title={tr('action.update')}
								onclick={(event) => {
									event.stopPropagation();
									onUpdate(row.build);
								}}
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
