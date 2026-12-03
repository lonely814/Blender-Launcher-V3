<script lang="ts">
	/** 构建列表里统一使用的网络图标。没开启时什么都不渲染。 */
	import { NETWORK_ICONS } from '$lib/api';
	import { settings } from '$lib/stores';

	let { size = 18 }: { size?: number } = $props();
	const src = $derived($settings?.network_icon ? NETWORK_ICONS[$settings.network_icon] : null);
</script>

{#if src}
	<img
		{src}
		alt=""
		aria-hidden="true"
		class="shrink-0 object-contain"
		style="width: {size}px; height: {size}px"
		loading="lazy"
		draggable="false"
	/>
{/if}
