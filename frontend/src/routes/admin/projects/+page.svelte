<script lang="ts">
	import { onMount } from 'svelte';
	import { getProjects, adminCreateProject, adminUpdateProject, adminDeleteProject } from '$lib/api';
	import type { Project } from '$lib/types';

	let projects = $state<Project[]>([]);
	let loading = $state(true);
	let error = $state('');
	let success = $state('');
	
	// Modal state
	let showModal = $state(false);
	let editingProject = $state<Project | null>(null);
	let saving = $state(false);

	// Form fields
	let title = $state('');
	let description = $state('');
	let short_description = $state('');
	let technologies = $state('');
	let category = $state('');
	let github_url = $state('');
	let live_url = $state('');
	let image_url = $state('');
	let featured = $state(false);
	let display_order = $state(0);

	onMount(loadProjects);

	async function loadProjects() {
		try {
			projects = await getProjects();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load projects';
		} finally {
			loading = false;
		}
	}

	function openCreateModal() {
		editingProject = null;
		title = '';
		description = '';
		short_description = '';
		technologies = '';
		category = '';
		github_url = '';
		live_url = '';
		image_url = '';
		featured = false;
		display_order = projects.length;
		showModal = true;
	}

	function openEditModal(project: Project) {
		editingProject = project;
		title = project.title;
		description = project.description;
		short_description = project.short_description || '';
		technologies = project.technologies;
		category = project.category || '';
		github_url = project.github_url || '';
		live_url = project.live_url || '';
		image_url = project.image_url || '';
		featured = project.featured;
		display_order = project.display_order;
		showModal = true;
	}

	function closeModal() {
		showModal = false;
		editingProject = null;
	}

	async function handleSubmit(e: Event) {
		e.preventDefault();
		saving = true;
		error = '';
		success = '';

		const data = {
			title, description, technologies, featured, display_order,
			short_description: short_description || undefined,
			category: category || undefined,
			github_url: github_url || undefined,
			live_url: live_url || undefined,
			image_url: image_url || undefined,
		};

		try {
			if (editingProject) {
				await adminUpdateProject(editingProject.id, data);
				success = 'Project updated successfully!';
			} else {
				await adminCreateProject(data as any);
				success = 'Project created successfully!';
			}
			closeModal();
			await loadProjects();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to save project';
		} finally {
			saving = false;
		}
	}

	async function handleDelete(project: Project) {
		if (!confirm(`Are you sure you want to delete "${project.title}"?`)) return;
		
		try {
			await adminDeleteProject(project.id);
			success = 'Project deleted successfully!';
			await loadProjects();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete project';
		}
	}
</script>

<div>
	<div class="flex items-center justify-between mb-6">
		<h1 class="text-2xl font-bold text-white">Projects</h1>
		<button
			onclick={openCreateModal}
			class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg"
		>
			+ Add Project
		</button>
	</div>

	{#if error}
		<div class="bg-red-900/50 border border-red-500 text-red-200 px-4 py-3 rounded mb-4">
			{error}
		</div>
	{/if}

	{#if success}
		<div class="bg-green-900/50 border border-green-500 text-green-200 px-4 py-3 rounded mb-4">
			{success}
		</div>
	{/if}

	{#if loading}
		<div class="flex items-center justify-center py-12">
			<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500"></div>
		</div>
	{:else if projects.length === 0}
		<div class="bg-gray-800 rounded-lg p-12 border border-gray-700 text-center">
			<p class="text-gray-400 mb-4">No projects yet</p>
			<button onclick={openCreateModal} class="text-blue-400 hover:text-blue-300">
				Add your first project →
			</button>
		</div>
	{:else}
		<div class="bg-gray-800 rounded-lg border border-gray-700 overflow-hidden">
			<table class="w-full">
				<thead class="bg-gray-700">
					<tr>
						<th class="px-4 py-3 text-left text-sm font-medium text-gray-300">Title</th>
						<th class="px-4 py-3 text-left text-sm font-medium text-gray-300">Category</th>
						<th class="px-4 py-3 text-left text-sm font-medium text-gray-300">Featured</th>
						<th class="px-4 py-3 text-left text-sm font-medium text-gray-300">Order</th>
						<th class="px-4 py-3 text-right text-sm font-medium text-gray-300">Actions</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-gray-700">
					{#each projects as project}
						<tr class="hover:bg-gray-700/50">
							<td class="px-4 py-3">
								<div class="text-white font-medium">{project.title}</div>
								<div class="text-gray-400 text-sm truncate max-w-xs">{project.technologies}</div>
							</td>
							<td class="px-4 py-3 text-gray-300">{project.category || '-'}</td>
							<td class="px-4 py-3">
								{#if project.featured}
									<span class="px-2 py-1 bg-yellow-900/50 text-yellow-300 text-xs rounded">Featured</span>
								{:else}
									<span class="text-gray-500">-</span>
								{/if}
							</td>
							<td class="px-4 py-3 text-gray-300">{project.display_order}</td>
							<td class="px-4 py-3 text-right space-x-2">
								<button
									onclick={() => openEditModal(project)}
									class="text-blue-400 hover:text-blue-300"
								>
									Edit
								</button>
								<button
									onclick={() => handleDelete(project)}
									class="text-red-400 hover:text-red-300"
								>
									Delete
								</button>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</div>

<!-- Modal -->
{#if showModal}
	<div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
		<div class="bg-gray-800 rounded-lg w-full max-w-2xl max-h-[90vh] overflow-y-auto">
			<div class="p-6 border-b border-gray-700">
				<h2 class="text-xl font-bold text-white">
					{editingProject ? 'Edit Project' : 'Add Project'}
				</h2>
			</div>

			<form onsubmit={handleSubmit} class="p-6 space-y-4">
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Title *</label>
						<input
							type="text"
							bind:value={title}
							required
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
						/>
					</div>

					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Category</label>
						<input
							type="text"
							bind:value={category}
							placeholder="e.g., Web App, Mobile, CLI"
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
						/>
					</div>
				</div>

				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Short Description</label>
					<input
						type="text"
						bind:value={short_description}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Description *</label>
					<textarea
						bind:value={description}
						required
						rows={4}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					></textarea>
				</div>

				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Technologies * (comma-separated)</label>
					<input
						type="text"
						bind:value={technologies}
						required
						placeholder="e.g., React, Node.js, PostgreSQL"
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">GitHub URL</label>
						<input
							type="url"
							bind:value={github_url}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
						/>
					</div>

					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Live URL</label>
						<input
							type="url"
							bind:value={live_url}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
						/>
					</div>
				</div>

				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Image URL</label>
					<input
						type="url"
						bind:value={image_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Display Order</label>
						<input
							type="number"
							bind:value={display_order}
							class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
						/>
					</div>

					<div class="flex items-center pt-8">
						<label class="flex items-center cursor-pointer">
							<input
								type="checkbox"
								bind:checked={featured}
								class="mr-2 rounded bg-gray-700 border-gray-600"
							/>
							<span class="text-gray-300">Featured Project</span>
						</label>
					</div>
				</div>

				<div class="flex justify-end gap-3 pt-4 border-t border-gray-700">
					<button
						type="button"
						onclick={closeModal}
						class="px-4 py-2 text-gray-300 hover:text-white"
					>
						Cancel
					</button>
					<button
						type="submit"
						disabled={saving}
						class="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg disabled:opacity-50"
					>
						{saving ? 'Saving...' : (editingProject ? 'Update' : 'Create')}
					</button>
				</div>
			</form>
		</div>
	</div>
{/if}
