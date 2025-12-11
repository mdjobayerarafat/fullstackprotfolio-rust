<script lang="ts">
	import { onMount } from 'svelte';
	import { getEducation, adminCreateEducation, adminUpdateEducation, adminDeleteEducation } from '$lib/api';
	import type { Education } from '$lib/types';

	let educationList = $state<Education[]>([]);
	let loading = $state(true);
	let error = $state('');
	let success = $state('');
	
	let showModal = $state(false);
	let editingEdu = $state<Education | null>(null);
	let saving = $state(false);

	let institution = $state('');
	let degree = $state('');
	let field_of_study = $state('');
	let description = $state('');
	let location = $state('');
	let start_date = $state('');
	let end_date = $state('');
	let gpa = $state('');
	let institution_url = $state('');
	let display_order = $state(0);

	onMount(loadEducation);

	async function loadEducation() {
		try {
			educationList = await getEducation();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load education';
		} finally {
			loading = false;
		}
	}

	function openCreateModal() {
		editingEdu = null;
		institution = '';
		degree = '';
		field_of_study = '';
		description = '';
		location = '';
		start_date = '';
		end_date = '';
		gpa = '';
		institution_url = '';
		display_order = educationList.length;
		showModal = true;
	}

	function openEditModal(edu: Education) {
		editingEdu = edu;
		institution = edu.institution;
		degree = edu.degree;
		field_of_study = edu.field_of_study;
		description = edu.description || '';
		location = edu.location || '';
		start_date = edu.start_date;
		end_date = edu.end_date || '';
		gpa = edu.gpa || '';
		institution_url = edu.institution_url || '';
		display_order = edu.display_order;
		showModal = true;
	}

	function closeModal() {
		showModal = false;
		editingEdu = null;
	}

	async function handleSubmit(e: Event) {
		e.preventDefault();
		saving = true;
		error = '';
		success = '';

		const data = {
			institution, degree, field_of_study, start_date, display_order,
			description: description || undefined,
			location: location || undefined,
			end_date: end_date || undefined,
			gpa: gpa || undefined,
			institution_url: institution_url || undefined,
		};

		try {
			if (editingEdu) {
				await adminUpdateEducation(editingEdu.id, data);
				success = 'Education updated!';
			} else {
				await adminCreateEducation(data as any);
				success = 'Education created!';
			}
			closeModal();
			await loadEducation();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to save';
		} finally {
			saving = false;
		}
	}

	async function handleDelete(edu: Education) {
		if (!confirm(`Delete "${edu.institution}"?`)) return;
		try {
			await adminDeleteEducation(edu.id);
			success = 'Deleted!';
			await loadEducation();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete';
		}
	}
</script>

<div>
	<div class="flex items-center justify-between mb-6">
		<h1 class="text-2xl font-bold text-white">Education</h1>
		<button onclick={openCreateModal} class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg">
			+ Add Education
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
	{:else if educationList.length === 0}
		<div class="bg-gray-800 rounded-lg p-12 border border-gray-700 text-center">
			<p class="text-gray-400 mb-4">No education entries yet</p>
			<button onclick={openCreateModal} class="text-blue-400 hover:text-blue-300">Add your first education →</button>
		</div>
	{:else}
		<div class="space-y-4">
			{#each educationList as edu}
				<div class="bg-gray-800 rounded-lg border border-gray-700 p-4">
					<div class="flex items-start justify-between">
						<div>
							<h3 class="text-lg font-medium text-white">{edu.degree} in {edu.field_of_study}</h3>
							<p class="text-blue-400">{edu.institution}</p>
							<p class="text-gray-400 text-sm">
								{edu.start_date} - {edu.end_date || 'Present'}
								{#if edu.location} • {edu.location}{/if}
								{#if edu.gpa} • GPA: {edu.gpa}{/if}
							</p>
							{#if edu.description}
								<p class="text-gray-300 mt-2 text-sm">{edu.description}</p>
							{/if}
						</div>
						<div class="space-x-2">
							<button onclick={() => openEditModal(edu)} class="text-blue-400 hover:text-blue-300">Edit</button>
							<button onclick={() => handleDelete(edu)} class="text-red-400 hover:text-red-300">Delete</button>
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
				<h2 class="text-xl font-bold text-white">{editingEdu ? 'Edit Education' : 'Add Education'}</h2>
			</div>
			<form onsubmit={handleSubmit} class="p-6 space-y-4">
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Institution *</label>
					<input type="text" bind:value={institution} required class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
				</div>
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Degree *</label>
						<input type="text" bind:value={degree} required placeholder="e.g., Bachelor's" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Field of Study *</label>
						<input type="text" bind:value={field_of_study} required placeholder="e.g., Computer Science" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Description</label>
					<textarea bind:value={description} rows={3} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"></textarea>
				</div>
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Location</label>
						<input type="text" bind:value={location} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">GPA</label>
						<input type="text" bind:value={gpa} placeholder="e.g., 3.8" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
				</div>
				<div class="grid grid-cols-1 md:grid-cols-2 gap-4">
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">Start Date *</label>
						<input type="text" bind:value={start_date} required placeholder="e.g., Sep 2018" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
					<div>
						<label class="block text-sm font-medium text-gray-300 mb-2">End Date</label>
						<input type="text" bind:value={end_date} placeholder="e.g., May 2022" class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
					</div>
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Institution URL</label>
					<input type="url" bind:value={institution_url} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
				</div>
				<div class="flex justify-end gap-3 pt-4 border-t border-gray-700">
					<button type="button" onclick={closeModal} class="px-4 py-2 text-gray-300 hover:text-white">Cancel</button>
					<button type="submit" disabled={saving} class="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg disabled:opacity-50">
						{saving ? 'Saving...' : (editingEdu ? 'Update' : 'Create')}
					</button>
				</div>
			</form>
		</div>
	</div>
{/if}
