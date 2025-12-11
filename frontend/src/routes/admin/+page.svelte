<script lang="ts">
	import { onMount } from 'svelte';
	import { getDashboardStats, adminGetUnreadMessages } from '$lib/api';
	import type { DashboardStats, ContactMessage } from '$lib/types';

	let stats = $state<DashboardStats | null>(null);
	let recentMessages = $state<ContactMessage[]>([]);
	let loading = $state(true);
	let error = $state('');

	onMount(async () => {
		try {
			const [dashboardStats, messages] = await Promise.all([
				getDashboardStats(),
				adminGetUnreadMessages()
			]);
			stats = dashboardStats;
			recentMessages = messages.slice(0, 5);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load dashboard';
		} finally {
			loading = false;
		}
	});

	const statCards = $derived([
		{ label: 'Projects', value: stats?.total_projects ?? 0, icon: '💼', color: 'blue', href: '/admin/projects' },
		{ label: 'Skills', value: stats?.total_skills ?? 0, icon: '🎯', color: 'green', href: '/admin/skills' },
		{ label: 'Experience', value: stats?.total_experiences ?? 0, icon: '📋', color: 'purple', href: '/admin/experience' },
		{ label: 'Education', value: stats?.total_education ?? 0, icon: '🎓', color: 'yellow', href: '/admin/education' },
		{ label: 'Messages', value: stats?.total_messages ?? 0, icon: '✉️', color: 'pink', href: '/admin/messages' },
		{ label: 'Unread', value: stats?.unread_messages ?? 0, icon: '🔔', color: 'red', href: '/admin/messages' },
	]);
</script>

<div>
	<h1 class="text-2xl font-bold text-white mb-6">Dashboard</h1>

	{#if loading}
		<div class="flex items-center justify-center py-12">
			<div class="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500"></div>
		</div>
	{:else if error}
		<div class="bg-red-900/50 border border-red-500 text-red-200 px-4 py-3 rounded">
			{error}
		</div>
	{:else}
		<!-- Stats Grid -->
		<div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4 mb-8">
			{#each statCards as card}
				<a
					href={card.href}
					class="bg-gray-800 rounded-lg p-6 border border-gray-700 hover:border-gray-600 transition-colors"
				>
					<div class="flex items-center justify-between">
						<div>
							<p class="text-gray-400 text-sm">{card.label}</p>
							<p class="text-3xl font-bold text-white mt-1">{card.value}</p>
						</div>
						<div class="text-4xl">{card.icon}</div>
					</div>
				</a>
			{/each}
		</div>

		<!-- Quick Actions -->
		<div class="bg-gray-800 rounded-lg p-6 border border-gray-700 mb-8">
			<h2 class="text-lg font-semibold text-white mb-4">Quick Actions</h2>
			<div class="flex flex-wrap gap-3">
				<a href="/admin/projects" class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors">
					+ Add Project
				</a>
				<a href="/admin/skills" class="px-4 py-2 bg-green-600 hover:bg-green-700 text-white rounded-lg transition-colors">
					+ Add Skill
				</a>
				<a href="/admin/experience" class="px-4 py-2 bg-purple-600 hover:bg-purple-700 text-white rounded-lg transition-colors">
					+ Add Experience
				</a>
				<a href="/admin/education" class="px-4 py-2 bg-yellow-600 hover:bg-yellow-700 text-white rounded-lg transition-colors">
					+ Add Education
				</a>
			</div>
		</div>

		<!-- Recent Messages -->
		{#if recentMessages.length > 0}
			<div class="bg-gray-800 rounded-lg p-6 border border-gray-700">
				<div class="flex items-center justify-between mb-4">
					<h2 class="text-lg font-semibold text-white">Unread Messages</h2>
					<a href="/admin/messages" class="text-blue-400 hover:text-blue-300 text-sm">
						View all →
					</a>
				</div>
				<div class="space-y-3">
					{#each recentMessages as message}
						<div class="bg-gray-700/50 rounded-lg p-4">
							<div class="flex items-center justify-between mb-2">
								<span class="font-medium text-white">{message.name}</span>
								<span class="text-xs text-gray-400">{message.created_at}</span>
							</div>
							<p class="text-gray-300 text-sm">{message.email}</p>
							{#if message.subject}
								<p class="text-gray-400 text-sm mt-1">{message.subject}</p>
							{/if}
						</div>
					{/each}
				</div>
			</div>
		{/if}
	{/if}
</div>
