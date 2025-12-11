<script lang="ts">
	import { onMount } from 'svelte';
	import { getProfile, adminCreateProfile, adminUpdateProfile } from '$lib/api';
	import type { Profile } from '$lib/types';

	let profile = $state<Profile | null>(null);
	let loading = $state(true);
	let saving = $state(false);
	let error = $state('');
	let success = $state('');

	// Form fields
	let name = $state('');
	let title = $state('');
	let bio = $state('');
	let email = $state('');
	let phone = $state('');
	let location = $state('');
	let avatar_url = $state('');
	let resume_url = $state('');
	let github_url = $state('');
	let linkedin_url = $state('');
	let twitter_url = $state('');
	let website_url = $state('');

	onMount(async () => {
		try {
			profile = await getProfile();
			if (profile && profile.id > 0) {
				name = profile.name || '';
				title = profile.title || '';
				bio = profile.bio || '';
				email = profile.email || '';
				phone = profile.phone || '';
				location = profile.location || '';
				avatar_url = profile.avatar_url || '';
				resume_url = profile.resume_url || '';
				github_url = profile.github_url || '';
				linkedin_url = profile.linkedin_url || '';
				twitter_url = profile.twitter_url || '';
				website_url = profile.website_url || '';
			}
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load profile';
		} finally {
			loading = false;
		}
	});

	async function handleSubmit(e: Event) {
		e.preventDefault();
		saving = true;
		error = '';
		success = '';

		const data = {
			name, title, bio, email,
			phone: phone || undefined,
			location: location || undefined,
			avatar_url: avatar_url || undefined,
			resume_url: resume_url || undefined,
			github_url: github_url || undefined,
			linkedin_url: linkedin_url || undefined,
			twitter_url: twitter_url || undefined,
			website_url: website_url || undefined,
		};

		try {
			if (profile && profile.id > 0) {
				profile = await adminUpdateProfile(profile.id, data);
			} else {
				profile = await adminCreateProfile(data as any);
			}
			success = 'Profile saved successfully!';
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to save profile';
		} finally {
			saving = false;
		}
	}
</script>

<div>
	<h1 class="text-2xl font-bold text-white mb-6">Edit Profile</h1>

	{#if loading}
		<div class="flex items-center justify-center py-12">
			<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500"></div>
		</div>
	{:else}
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

		<form onsubmit={handleSubmit} class="bg-gray-800 rounded-lg p-6 border border-gray-700 space-y-6">
			<div class="grid grid-cols-1 md:grid-cols-2 gap-6">
				<div>
					<label for="name" class="block text-sm font-medium text-gray-300 mb-2">Name *</label>
					<input
						type="text"
						id="name"
						bind:value={name}
						required
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="title" class="block text-sm font-medium text-gray-300 mb-2">Title *</label>
					<input
						type="text"
						id="title"
						bind:value={title}
						required
						placeholder="e.g., Full Stack Developer"
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="email" class="block text-sm font-medium text-gray-300 mb-2">Email *</label>
					<input
						type="email"
						id="email"
						bind:value={email}
						required
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="phone" class="block text-sm font-medium text-gray-300 mb-2">Phone</label>
					<input
						type="tel"
						id="phone"
						bind:value={phone}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="location" class="block text-sm font-medium text-gray-300 mb-2">Location</label>
					<input
						type="text"
						id="location"
						bind:value={location}
						placeholder="e.g., San Francisco, CA"
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="avatar_url" class="block text-sm font-medium text-gray-300 mb-2">Avatar URL</label>
					<input
						type="url"
						id="avatar_url"
						bind:value={avatar_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>
			</div>

			<div>
				<label for="bio" class="block text-sm font-medium text-gray-300 mb-2">Bio *</label>
				<textarea
					id="bio"
					bind:value={bio}
					required
					rows={4}
					class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
				></textarea>
			</div>

			<div class="grid grid-cols-1 md:grid-cols-2 gap-6">
				<div>
					<label for="github_url" class="block text-sm font-medium text-gray-300 mb-2">GitHub URL</label>
					<input
						type="url"
						id="github_url"
						bind:value={github_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="linkedin_url" class="block text-sm font-medium text-gray-300 mb-2">LinkedIn URL</label>
					<input
						type="url"
						id="linkedin_url"
						bind:value={linkedin_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="twitter_url" class="block text-sm font-medium text-gray-300 mb-2">Twitter URL</label>
					<input
						type="url"
						id="twitter_url"
						bind:value={twitter_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="website_url" class="block text-sm font-medium text-gray-300 mb-2">Website URL</label>
					<input
						type="url"
						id="website_url"
						bind:value={website_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>

				<div>
					<label for="resume_url" class="block text-sm font-medium text-gray-300 mb-2">Resume URL</label>
					<input
						type="url"
						id="resume_url"
						bind:value={resume_url}
						class="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-blue-500"
					/>
				</div>
			</div>

			<div class="flex justify-end">
				<button
					type="submit"
					disabled={saving}
					class="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg disabled:opacity-50 disabled:cursor-not-allowed"
				>
					{saving ? 'Saving...' : 'Save Profile'}
				</button>
			</div>
		</form>
	{/if}
</div>
