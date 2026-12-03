import type { BuildRow, Tab } from '$lib/types';

type ClickModifiers = { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean };

/** 计算行点击后的选中集与新的锚点；仅 'library' 下 Ctrl/Cmd 切换单项、Shift 连选锚点到当前行。 */
export function resolveRowSelection(
	row: BuildRow,
	event: ClickModifiers,
	rows: readonly BuildRow[],
	selected: ReadonlySet<string>,
	anchor: string | null,
	mode: Tab
): { next: Set<string>; anchor: string } {
	const id = row.build.id;
	if (mode === 'library' && (event.ctrlKey || event.metaKey)) {
		const next = new Set(selected);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		return { next, anchor: id };
	}
	if (mode === 'library' && event.shiftKey && anchor) {
		const ids = rows.map((r) => r.build.id);
		const from = ids.indexOf(anchor);
		const to = ids.indexOf(id);
		if (from !== -1 && to !== -1) {
			const [lo, hi] = from < to ? [from, to] : [to, from];
			return { next: new Set(ids.slice(lo, hi + 1)), anchor };
		}
	}
	return { next: new Set([id]), anchor: id };
}
