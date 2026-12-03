import { writable, get } from 'svelte/store';
import { getCurrentWindow } from '@tauri-apps/api/window';

export type ThemeMode = 'dark' | 'light' | 'system';
export type Accent = 'orange' | 'blue' | 'green' | 'purple' | 'rose';
export type ResolvedTheme = 'dark' | 'light';

/**
 * 主题解析与落地。DOM 是唯一真相：切换只写 documentElement 的
 * data-theme，CSS 变量随之换整套配色，组件不需要知道主题存在。
 *
 * mode='system' 时跟随系统，并订阅系统变化（Windows 切深色模式实时生效）。
 */

export const themeMode = writable<ThemeMode>('dark');
export const resolvedTheme = writable<ResolvedTheme>('dark');
export const accentName = writable<Accent>('orange');
const media =
	typeof window !== 'undefined' ? window.matchMedia('(prefers-color-scheme: dark)') : null;

function systemTheme(): ResolvedTheme {
	return media?.matches ? 'dark' : 'light';
}

function apply(mode: ThemeMode, accent?: Accent): void {
	if (typeof document === 'undefined') return;
	const resolved = mode === 'system' ? systemTheme() : mode;
	document.documentElement.dataset.theme = resolved;
	resolvedTheme.set(resolved);
	if (accent) {
		document.documentElement.dataset.accent = accent;
		accentName.set(accent);
	}

	// 原生边框/阴影跟随（无边框窗口下影响系统级投影与 snap 预览）。
	// 权限缺失或 web 环境时静默失败，不影响 CSS 已生效的主题。
	void getCurrentWindow()
		.setTheme(resolved)
		.catch(() => undefined);
}

/** 设置主题模式：更新 store、写 DOM、同步原生窗口。 */
export function setThemeMode(mode: ThemeMode, accent?: Accent): void {
	themeMode.set(mode);
	apply(mode, accent);
}

/** 只换强调色板（不重算明暗）。 */
export function setAccent(accent: Accent): void {
	accentName.set(accent);
	if (typeof document !== 'undefined') document.documentElement.dataset.accent = accent;
}

/** 应用启动时调用一次：初始化当前值并挂上系统变化监听。 */
export function initTheme(mode: ThemeMode, accent: Accent = 'orange'): void {
	apply(mode, accent);
	themeMode.set(mode);
	media?.addEventListener('change', () => {
		if (get(themeMode) === 'system') apply('system');
	});
}

/** 当前模式（供非响应式调用点读取）。 */
export function currentMode(): ThemeMode {
	return get(themeMode);
}
