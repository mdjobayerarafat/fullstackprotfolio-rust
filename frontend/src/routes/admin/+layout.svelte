<script lang="ts">
	import { goto } from '$app/navigation';
	import { auth, isAuthenticated, currentUser } from '$lib/stores/auth';
	import { onMount } from 'svelte';
	import { page } from '$app/stores';

	let { children } = $props();
	let loading = $state(true);
	let sidebarOpen = $state(true);

	onMount(async () => {
		await auth.init();
		loading = false;
		
		// Redirect to login if not authenticated
		if (!$isAuthenticated) {
			goto('/login');
		}
	});

	// Check auth state changes
	$effect(() => {
		if (!loading && !$isAuthenticated) {
			goto('/login');
		}
	});

	async function handleLogout() {
		await auth.logout();
		goto('/login');
	}

	const navItems = [
		{ href: '/admin', label: 'Dashboard', icon: '📊' },
		{ href: '/admin/profile', label: 'Profile', icon: '👤' },
		{ href: '/admin/projects', label: 'Projects', icon: '💼' },
		{ href: '/admin/skills', label: 'Skills', icon: '🎯' },
		{ href: '/admin/experience', label: 'Experience', icon: '💼' },
		{ href: '/admin/education', label: 'Education', icon: '🎓' },
		{ href: '/admin/messages', label: 'Messages', icon: '✉️' },
	];
</script>

<svelte:head>
	<title>Admin | Portfolio</title>
</svelte:head>

{#if loading}
	<div class="min-h-screen bg-gray-900 flex items-center justify-center">
		<div class="text-white text-xl">Loading...</div>
	</div>
{:else if $isAuthenticated}
	<div class="min-h-screen bg-gray-900 flex">
		<!-- Sidebar -->
		<aside class="w-64 bg-gray-800 border-r border-gray-700 flex flex-col" class:hidden={!sidebarOpen}>
			<div class="p-4 border-b border-gray-700">
				<h1 class="text-xl font-bold text-white">Portfolio Admin</h1>
				<p class="text-sm text-gray-400">Welcome, {$currentUser?.username}</p>
			</div>

			<nav class="flex-1 p-4 space-y-1">
				{#each navItems as item}
					<a
						href={item.href}
						class="flex items-center px-4 py-2 rounded-lg text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
						class:bg-blue-600={$page.url.pathname === item.href}
						class:text-white={$page.url.pathname === item.href}
					>
						<span class="mr-3">{item.icon}</span>
						{item.label}
					</a>
				{/each}
			</nav>

			<div class="p-4 border-t border-gray-700 space-y-2">
				<a
					href="/"
					class="flex items-center px-4 py-2 rounded-lg text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
				>
					<span class="mr-3">🌐</span>
					View Site
				</a>
				<button
					onclick={handleLogout}
					class="w-full flex items-center px-4 py-2 rounded-lg text-red-400 hover:bg-red-900/30 hover:text-red-300 transition-colors"
				>
					<span class="mr-3">🚪</span>
					Logout
				</button>
			</div>
		</aside>

		<!-- Main Content -->
		<main class="flex-1 overflow-auto">
			<header class="bg-gray-800 border-b border-gray-700 p-4 flex items-center justify-between">
				<button
					onclick={() => sidebarOpen = !sidebarOpen}
					class="text-gray-400 hover:text-white p-2 rounded-lg hover:bg-gray-700"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"></path>
					</svg>
				</button>
				<div class="text-sm text-gray-400">
					Logged in as <span class="text-white">{$currentUser?.username}</span>
				</div>
			</header>

			<div class="p-6">
				{@render children()}
			</div>
		</main>
	</div>
{/if}
