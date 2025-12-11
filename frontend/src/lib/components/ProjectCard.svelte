<script lang="ts">
	import type { Project } from '$lib/types';

	interface Props {
		project: Project;
	}

	let { project }: Props = $props();

	let technologies = $derived(project.technologies.split(',').map(t => t.trim()));
</script>

<article class="bg-gray-800 rounded-xl overflow-hidden hover:transform hover:scale-[1.02] transition-all duration-300 shadow-lg hover:shadow-xl">
	{#if project.image_url}
		<div class="aspect-video overflow-hidden">
			<img 
				src={project.image_url} 
				alt={project.title}
				class="w-full h-full object-cover hover:scale-110 transition-transform duration-500"
			/>
		</div>
	{:else}
		<div class="aspect-video bg-gradient-to-br from-blue-600 to-purple-600 flex items-center justify-center">
			<span class="text-4xl font-bold text-white/50">{project.title.charAt(0)}</span>
		</div>
	{/if}
	
	<div class="p-6">
		<div class="flex items-start justify-between gap-2 mb-3">
			<h3 class="text-xl font-bold text-white">{project.title}</h3>
			{#if project.featured}
				<span class="px-2 py-1 text-xs font-medium bg-yellow-500/20 text-yellow-400 rounded-full">Featured</span>
			{/if}
		</div>
		
		<p class="text-gray-400 mb-4 line-clamp-3">{project.description}</p>
		
		<div class="flex flex-wrap gap-2 mb-4">
			{#each technologies as tech}
				<span class="px-2 py-1 text-xs font-medium bg-blue-500/20 text-blue-400 rounded-full">{tech}</span>
			{/each}
		</div>
		
		<div class="flex items-center gap-3">
			{#if project.github_url}
				<a 
					href={project.github_url} 
					target="_blank" 
					rel="noopener noreferrer"
					class="flex items-center gap-2 text-sm text-gray-300 hover:text-white transition-colors"
				>
					<svg class="w-4 h-4" fill="currentColor" viewBox="0 0 24 24">
						<path d="M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.035-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0024 12c0-6.63-5.37-12-12-12z"/>
					</svg>
					Code
				</a>
			{/if}
			
			{#if project.live_url}
				<a 
					href={project.live_url} 
					target="_blank" 
					rel="noopener noreferrer"
					class="flex items-center gap-2 text-sm text-gray-300 hover:text-white transition-colors"
				>
					<svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"/>
					</svg>
					Live Demo
				</a>
			{/if}
		</div>
	</div>
</article>
