<script lang="ts">
	import { onMount } from 'svelte';
	import { getExperiences, adminCreateExperience, adminUpdateExperience, adminDeleteExperience } from '$lib/api';
	import type { Experience } from '$lib/types';

	let experiences = $state<Experience[]>([]);
	let loading = $state(true);
	let error = $state('');
	let success = $state('');
	
	let showModal = $state(false);
	let editingExp = $state<Experience | null>(null);
	let saving = $state(false);

	let company = $state('');
	let position = $state('');
	let description = $state('');
	let location = $state('');
	let start_date = $state('');
	let end_date = $state('');
	let is_current = $state(false);
	let company_url = $state('');
	let technologies = $state('');
	let display_order = $state(0);

	onMount(loadExperiences);

	async function loadExperiences() {
		try {
			experiences = await getExperiences();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load experiences';
		} finally {
			loading = false;
		}
	}

	function openCreateModal() {
		editingExp = null;
		company = '';
		position = '';
		description = '';
		location = '';
		start_date = '';
		end_date = '';
		is_current = false;
		company_url = '';
		technologies = '';
		display_order = experiences.length;
		showModal = true;
	}

	function openEditModal(exp: Experience) {
		editingExp = exp;
		company = exp.company;
		position = exp.position;
		description = exp.description;
		location = exp.location || '';
		start_date = exp.start_date;
		end_date = exp.end_date || '';
		is_current = exp.is_current;
		company_url = exp.company_url || '';
		technologies = exp.technologies || '';
		display_order = exp.display_order;
		showModal = true;
	}

	function closeModal() {
		showModal = false;
		editingExp = null;
	}

	async function handleSubmit(e: Event) {
		e.preventDefault();
		saving = true;
		error = '';
		success = '';

		const data = {
			company, position, description, start_date, is_current, display_order,
			location: location || undefined,
			end_date: is_current ? undefined : (end_date || undefined),
			company_url: company_url || undefined,
			technologies: technologies || undefined,
		};

		try {
			if (editingExp) {
				await adminUpdateExperience(editingExp.id, data);
				success = 'Experience updated!';
			} else {
				await adminCreateExperience(data as any);
				success = 'Experience created!';
			}
			closeModal();
			await loadExperiences();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to save';
		} finally {
			saving = false;
		}
	}

	async function handleDelete(exp: Experience) {
		if (!confirm(`Delete experience at "${exp.company}"?`)) return;
		try {
			await adminDeleteExperience(exp.id);
			success = 'Deleted!';
			await loadExperiences();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete';
		}
	}
</script>

<div>
	<div class="flex items-center justify-between mb-6">
		<h1 class="text-2xl font-bold text-white">Experience</h1>
		<button onclick={openCreateModal} class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg">
			+ Add Experience
		</button>
	</div>

	{#if error}
		<div class="bg-red-900/50 border border-red-500 text-red-200 px-4 py-3 rounded mb-4">{error}</div>
	{/if}
	{#if success}
		<div class="bg-green-900/50 border border-green-500 text-green-200 px-4 py-3 rounded mb-4">{success}</div>
	{/if}

	{#if loading}
		<div class="flex items-center justify-center py-12">
			<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500"></div>
		</div>
	{:else if experiences.length === 0}
		<div class="bg-gray-800 rounded-lg p-12 border border-gray-700 text-center">
			<p class="text-gray-400 mb-4">No experiences yet</p>
			<button onclick={openCreateModal} class="text-blue-400 hover:text-blue-300">Add your first experience →</button>
		</div>
	{:else}
		<div class="space-y-4">
			{#each experiences as exp}
				<div class="bg-gray-800 rounded-lg border border-gray-700 p-4">
					<div class="flex items-start justify-between">
						<div>
							<h3 class="text-lg font-medium text-white">{exp.position}</h3>
							<p class="text-blue-400">{exp.company}</p>
							<p class="text-gray-400 text-sm">
								{exp.start_date} - {exp.is_current ? 'Present' : exp.end_date}
								{#if exp.location} • {exp.location}{/if}
							</p>
							<p class="text-gray-300 mt-2 text-sm">{exp.description}</p>
							{#if exp.technologies}
								<p class="text-gray-500 text-xs mt-2">{exp.technologies}</p>
							{/if}
						</div>
						<div class="space-x-2">
							<button onclick={() => openEditModal(exp)} class="text-blue-400 hover:text-blue-300">Edit</button>
							<button onclick={() => handleDelete(exp)} class="text-red-400 hover:text-red-300">Delete</button>
						</div>
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>

{#if showModal}
	<div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
		<div class="bg-gray-800 rounded-lg w-full max-w-2xl max-h-[90vh] overflow-y-auto">
			<div class="p-6 border-b border-gray-700">
				<h2 class="text-xl font-bold text-white">{editingExp ? 'Edit Experience' : 'Add Experience'}</h2>
			</div>
			<form onsubmit={handleSubmit} class="p-6 space-y-4">
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Company *</label>
						<input type="text" bind:value={company} required class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Position *</label>
						<input type="text" bind:value={position} required class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Description *</label>
					<textarea bind:value={description} required rows={3} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"></textarea>
				</div>
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Location</label>
						<input type="text" bind:value={location} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Company URL</label>
						<input type="url" bind:value={company_url} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
				</div>
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Start Date *</label>
						<input type="text" bind:value={start_date} required placeholder="e.g., Jan 2022" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">End Date</label>
						<input type="text" bind:value={end_date} disabled={is_current} placeholder="e.g., Dec 2023" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500 disabled:opacity-50" />
					</div>
				</div>
				<div class="flex items-center">
					<label class="flex items-center cursor-pointer">
						<input type="checkbox" bind:checked={is_current} class="mr-2 rounded bg-gray-700 border-gray-600" />
						<span class="text-gray-300">Currently working here</span>
					</label>
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Technologies</label>
					<input type="text" bind:value={technologies} placeholder="e.g., React, Node.js" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
				</div>
				<div class="flex justify-end gap-3 pt-4 border-t border-gray-700">
					<button type="button" onclick={closeModal} class="px-4 py-2 text-gray-300 hover:text-white">Cancel</button>
					<button type="submit" disabled={saving} class="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg disabled:opacity-50">
						{saving ? 'Saving...' : (editingExp ? 'Update' : 'Create')}
					</button>
				</div>
			</form>
		</div>
	</div>
{/if}
