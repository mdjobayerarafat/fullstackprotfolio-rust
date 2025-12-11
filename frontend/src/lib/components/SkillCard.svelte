<script lang="ts">
	import type { Skill } from '$lib/types';

	interface Props {
		skill: Skill;
	}

	let { skill }: Props = $props();
</script>

<div class="bg-gray-800 rounded-lg p-4 hover:bg-gray-750 transition-colors">
	<div class="flex items-center gap-3 mb-3">
		{#if skill.icon_url}
			<img src={skill.icon_url} alt={skill.name} class="w-8 h-8 object-contain" />
		{:else}
			<div class="w-8 h-8 rounded-full bg-blue-500/20 flex items-center justify-center">
				<span class="text-blue-400 font-bold text-sm">{skill.name.charAt(0)}</span>
			</div>
		{/if}
		<span class="font-medium text-white">{skill.name}</span>
	</div>
	
	<div class="relative">
		<div class="h-2 bg-gray-700 rounded-full overflow-hidden">
			<div 
				class="h-full bg-gradient-to-r from-blue-500 to-purple-500 rounded-full transition-all duration-500"
				style="width: {skill.proficiency}%"
			></div>
		</div>
		<span class="absolute right-0 -top-6 text-xs text-gray-400">{skill.proficiency}%</span>
	</div>
</div>
