<script lang="ts">
	import type { Experience } from '$lib/types';

	interface Props {
		experience: Experience;
	}

	let { experience }: Props = $props();

	function formatDate(dateStr: string): string {
		const date = new Date(dateStr);
		return date.toLocaleDateString('en-US', { month: 'short', year: 'numeric' });
	}
</script>

<div class="relative pl-8 pb-8 border-l-2 border-gray-700 last:pb-0">
	<!-- Timeline dot -->
	<div class="absolute left-[-9px] top-0 w-4 h-4 rounded-full bg-blue-500 border-4 border-gray-900"></div>
	
	<div class="bg-gray-800 rounded-xl p-6 hover:bg-gray-750 transition-colors">
		<div class="flex flex-col md:flex-row md:items-center md:justify-between gap-2 mb-2">
			<h3 class="text-xl font-bold text-white">{experience.position}</h3>
			<div class="flex items-center gap-2 text-sm text-gray-400">
				<span>{formatDate(experience.start_date)}</span>
				<span>-</span>
				<span>{experience.current ? 'Present' : experience.end_date ? formatDate(experience.end_date) : ''}</span>
			</div>
		</div>
		
		<div class="flex items-center gap-2 mb-4">
			{#if experience.company_url}
				<a 
					href={experience.company_url} 
					target="_blank" 
					rel="noopener noreferrer"
					class="text-blue-400 hover:text-blue-300 font-medium transition-colors"
				>
					{experience.company}
				</a>
			{:else}
				<span class="text-blue-400 font-medium">{experience.company}</span>
			{/if}
			
			{#if experience.location}
				<span class="text-gray-500">•</span>
				<span class="text-gray-400">{experience.location}</span>
			{/if}
			
			{#if experience.current}
				<span class="ml-2 px-2 py-0.5 text-xs font-medium bg-green-500/20 text-green-400 rounded-full">Current</span>
			{/if}
		</div>
		
		<p class="text-gray-300 leading-relaxed whitespace-pre-line">{experience.description}</p>
	</div>
</div>
