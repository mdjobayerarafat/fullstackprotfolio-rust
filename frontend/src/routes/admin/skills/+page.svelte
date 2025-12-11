<script lang="ts">
	import { onMount } from 'svelte';
	import { getSkills, adminCreateSkill, adminUpdateSkill, adminDeleteSkill } from '$lib/api';
	import type { Skill } from '$lib/types';

	let skills = $state<Skill[]>([]);
	let loading = $state(true);
	let error = $state('');
	let success = $state('');
	
	let showModal = $state(false);
	let editingSkill = $state<Skill | null>(null);
	let saving = $state(false);

	let name = $state('');
	let category = $state('');
	let proficiency = $state(80);
	let icon_url = $state('');
	let display_order = $state(0);

	const categories = ['Frontend', 'Backend', 'Database', 'DevOps', 'Tools', 'Languages', 'Other'];

	onMount(loadSkills);

	async function loadSkills() {
		try {
			skills = await getSkills();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load skills';
		} finally {
			loading = false;
		}
	}

	function openCreateModal() {
		editingSkill = null;
		name = '';
		category = 'Frontend';
		proficiency = 80;
		icon_url = '';
		display_order = skills.length;
		showModal = true;
	}

	function openEditModal(skill: Skill) {
		editingSkill = skill;
		name = skill.name;
		category = skill.category;
		proficiency = skill.proficiency;
		icon_url = skill.icon_url || '';
		display_order = skill.display_order;
		showModal = true;
	}

	function closeModal() {
		showModal = false;
		editingSkill = null;
	}

	async function handleSubmit(e: Event) {
		e.preventDefault();
		saving = true;
		error = '';
		success = '';

		const data = {
			name, category, proficiency, display_order,
			icon_url: icon_url || undefined,
		};

		try {
			if (editingSkill) {
				await adminUpdateSkill(editingSkill.id, data);
				success = 'Skill updated successfully!';
			} else {
				await adminCreateSkill(data);
				success = 'Skill created successfully!';
			}
			closeModal();
			await loadSkills();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to save skill';
		} finally {
			saving = false;
		}
	}

	async function handleDelete(skill: Skill) {
		if (!confirm(`Delete "${skill.name}"?`)) return;
		try {
			await adminDeleteSkill(skill.id);
			success = 'Skill deleted!';
			await loadSkills();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete skill';
		}
	}

	const groupedSkills = $derived(() => {
		const groups: Record<string, Skill[]> = {};
		for (const skill of skills) {
			if (!groups[skill.category]) groups[skill.category] = [];
			groups[skill.category].push(skill);
		}
		return groups;
	});
</script>

<div>
	<div class="flex items-center justify-between mb-6">
		<h1 class="text-2xl font-bold text-white">Skills</h1>
		<button onclick={openCreateModal} class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg">
			+ Add Skill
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
	{:else if skills.length === 0}
		<div class="bg-gray-800 rounded-lg p-12 border border-gray-700 text-center">
			<p class="text-gray-400 mb-4">No skills yet</p>
			<button onclick={openCreateModal} class="text-blue-400 hover:text-blue-300">Add your first skill →</button>
		</div>
	{:else}
		<div class="space-y-6">
			{#each Object.entries(groupedSkills()) as [cat, catSkills]}
				<div class="bg-gray-800 rounded-lg border border-gray-700 overflow-hidden">
					<div class="bg-gray-700 px-4 py-2">
						<h3 class="font-medium text-white">{cat}</h3>
					</div>
					<div class="divide-y divide-gray-700">
						{#each catSkills as skill}
							<div class="px-4 py-3 flex items-center justify-between hover:bg-gray-700/50">
								<div class="flex items-center gap-4">
									<span class="text-white font-medium">{skill.name}</span>
									<div class="w-32 bg-gray-600 rounded-full h-2">
										<div class="bg-blue-500 h-2 rounded-full" style="width: {skill.proficiency}%"></div>
									</div>
									<span class="text-gray-400 text-sm">{skill.proficiency}%</span>
								</div>
								<div class="space-x-2">
									<button onclick={() => openEditModal(skill)} class="text-blue-400 hover:text-blue-300">Edit</button>
									<button onclick={() => handleDelete(skill)} class="text-red-400 hover:text-red-300">Delete</button>
								</div>
							</div>
						{/each}
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>

{#if showModal}
	<div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
		<div class="bg-gray-800 rounded-lg w-full max-w-md">
			<div class="p-6 border-b border-gray-700">
				<h2 class="text-xl font-bold text-white">{editingSkill ? 'Edit Skill' : 'Add Skill'}</h2>
			</div>
			<form onsubmit={handleSubmit} class="p-6 space-y-4">
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Name *</label>
					<input type="text" bind:value={name} required class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Category *</label>
					<select bind:value={category} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500">
						{#each categories as cat}
							<option value={cat}>{cat}</option>
						{/each}
					</select>
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Proficiency ({proficiency}%)</label>
					<input type="range" bind:value={proficiency} min="0" max="100" class="w-full" />
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Icon URL</label>
					<input type="url" bind:value={icon_url} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
				</div>
				<div>
					<label class="block text-sm font-medium text-gray-300 mb-2">Display Order</label>
					<input type="number" bind:value={display_order} class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500" />
				</div>
				<div class="flex justify-end gap-3 pt-4 border-t border-gray-700">
					<button type="button" onclick={closeModal} class="px-4 py-2 text-gray-300 hover:text-white">Cancel</button>
					<button type="submit" disabled={saving} class="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg disabled:opacity-50">
						{saving ? 'Saving...' : (editingSkill ? 'Update' : 'Create')}
					</button>
				</div>
			</form>
		</div>
	</div>
{/if}
