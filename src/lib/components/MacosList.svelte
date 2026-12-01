<script lang="ts">
	/**
	 * macOS 原生感布局：分组圆角列表 + 半透明材质 + 柔和阴影。
	 *
	 * 与 BuildList 共用 rows / 事件语义，但视觉走 AppKit 风格：
	 * - 每条构建是一个圆角分组行，行间有间距，外层是半透明材质容器；
	 * - 选中态是系统蓝填充（--menu-select），文字反白；
	 * - 启动按钮做成 macOS 的圆角胶囊按钮。
	 * 不依赖虚拟滚动：数量在浏览器可承受范围内。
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

<div class="min-h-0 flex-1 overflow-y-auto bg-surface-1/40 p-4 backdrop-blur-xl">
	{#if rows.length === 0}
		<div class="flex h-full flex-col items-center justify-center gap-3 px-6 text-center">
			<svg
				width="32"
				height="32"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.6"
				class="text-ink-3/70"
				aria-hidden="true"
			>
				<rect x="3" y="4" width="18" height="16" rx="3" />
				<path d="M3 9h18M8 13h8M8 16h5" />
			</svg>
			<p class="max-w-[280px] text-[13px] leading-relaxed text-ink-2">{emptyText}</p>
			{#if onReload}
				<button
					class="h-7 rounded-lg border border-surface-4/80 bg-surface-2/70 px-3 text-[12px] text-ink-1 shadow-sm transition hover:bg-surface-3"
					onclick={onReload}
				>
					{tr('action.reload')}
				</button>
			{/if}
		</div>
	{:else}
		<div class="mx-auto flex max-w-[900px] flex-col gap-2">
			{#each rows as row (row.build.id)}
				{@const isSelected = selected.has(row.build.id)}
				<div
					class="group flex items-center gap-3 rounded-xl border px-3.5 py-2.5 shadow-sm backdrop-blur-md transition-all duration-150
						{isSelected
						? 'border-transparent bg-menu-select text-white shadow-md'
						: 'border-surface-4/50 bg-surface-2/75 hover:border-surface-5/70 hover:bg-surface-3/80'}"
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
					<!-- 版本 / 分支 -->
					<div class="min-w-0 flex-1">
						<div class="flex items-center gap-2">
							<span
								class="min-w-0 truncate text-[14px] font-semibold tabular-nums {isSelected ? 'text-white' : 'text-ink-1'}"
								title={row.build.version}
							>
								{row.build.version}
							</span>
							{#if row.build.is_installed}
								<span
									class="shrink-0 rounded-full px-1.5 py-0.5 text-[10px] font-medium {isSelected
										? 'bg-white/20 text-white'
										: 'bg-success/20 text-success'}"
								>
									{tr('ext.badgeInstalled')}
								</span>
							{/if}
						</div>
						<div class="mt-0.5 flex items-center gap-2 text-[11.5px] {isSelected ? 'text-white/70' : 'text-ink-2'}">
							<span class="truncate" title={branchText(row.build)}>{branchText(row.build)}</span>
							<span class="text-ink-3/70">·</span>
							<span class="shrink-0 tabular-nums">{dateText(row.build)}</span>
						</div>
					</div>

					<!-- 运行中实例 -->
					{#if row.instances > 0}
						<span
							class="flex h-5 min-w-5 shrink-0 items-center justify-center rounded-full bg-accent px-1.5 text-[10px] font-semibold text-accent-ink"
							title={tr('action.runningInstances')}
						>
							{row.instances}
						</span>
					{/if}

					<!-- 操作按钮 -->
					<div class="flex shrink-0 items-center gap-1.5">
						<button
							class="h-7 rounded-lg px-3 text-[12px] font-medium text-white shadow-sm transition hover:brightness-110 active:brightness-95
								{row.action === 'running' ? 'bg-accent' : 'bg-success'}"
							onclick={(event) => {
								event.stopPropagation();
								onAction(row.build);
							}}
						>
							{actionLabel(row.action)}
						</button>
						{#if updateOf(row.build)}
							<button
								class="flex h-7 w-7 items-center justify-center rounded-lg bg-info/20 text-info shadow-sm transition hover:bg-info/40"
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
