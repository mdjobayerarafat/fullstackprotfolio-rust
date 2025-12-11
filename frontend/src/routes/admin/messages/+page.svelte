<script lang="ts">
	import { onMount } from 'svelte';
	import { adminGetMessages, adminMarkMessageRead, adminDeleteMessage } from '$lib/api';
	import type { ContactMessage } from '$lib/types';

	let messages = $state<ContactMessage[]>([]);
	let loading = $state(true);
	let error = $state('');
	let success = $state('');
	let selectedMessage = $state<ContactMessage | null>(null);

	onMount(loadMessages);

	async function loadMessages() {
		try {
			messages = await adminGetMessages();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load messages';
		} finally {
			loading = false;
		}
	}

	async function markAsRead(msg: ContactMessage) {
		if (msg.is_read) return;
		try {
			await adminMarkMessageRead(msg.id!);
			msg.is_read = true;
			messages = [...messages];
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to mark as read';
		}
	}

	async function handleDelete(msg: ContactMessage) {
		if (!confirm('Delete this message?')) return;
		try {
			await adminDeleteMessage(msg.id!);
			messages = messages.filter(m => m.id !== msg.id);
			if (selectedMessage?.id === msg.id) selectedMessage = null;
			success = 'Message deleted!';
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to delete';
		}
	}

	function selectMessage(msg: ContactMessage) {
		selectedMessage = msg;
		markAsRead(msg);
	}
</script>

<div>
	<h1 class="text-2xl font-bold text-white mb-6">Messages</h1>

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
	{:else if messages.length === 0}
		<div class="bg-gray-800 rounded-lg p-12 border border-gray-700 text-center">
			<p class="text-gray-400">No messages yet</p>
		</div>
	{:else}
		<div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
			<!-- Message List -->
			<div class="bg-gray-800 rounded-lg border border-gray-700 overflow-hidden">
				<div class="bg-gray-700 px-4 py-3">
					<h2 class="font-medium text-white">Inbox ({messages.length})</h2>
				</div>
				<div class="divide-y divide-gray-700 max-h-[600px] overflow-y-auto">
					{#each messages as msg}
						<button
							onclick={() => selectMessage(msg)}
							class="w-full text-left px-4 py-3 hover:bg-gray-700/50 transition-colors"
							class:bg-blue-900/20={selectedMessage?.id === msg.id}
						>
							<div class="flex items-center justify-between">
								<span class="font-medium text-white" class:font-bold={!msg.is_read}>
									{msg.name}
								</span>
								<span class="text-xs text-gray-500">{msg.created_at}</span>
							</div>
							<p class="text-gray-400 text-sm">{msg.email}</p>
							{#if msg.subject}
								<p class="text-gray-300 text-sm truncate mt-1">{msg.subject}</p>
							{/if}
							{#if !msg.is_read}
								<span class="inline-block mt-1 px-2 py-0.5 bg-blue-900/50 text-blue-300 text-xs rounded">New</span>
							{/if}
						</button>
					{/each}
				</div>
			</div>

			<!-- Message Detail -->
			<div class="bg-gray-800 rounded-lg border border-gray-700 overflow-hidden">
				{#if selectedMessage}
					<div class="bg-gray-700 px-4 py-3 flex items-center justify-between">
						<h2 class="font-medium text-white">Message Detail</h2>
						<button
							onclick={() => handleDelete(selectedMessage!)}
							class="text-red-400 hover:text-red-300 text-sm"
						>
							Delete
						</button>
					</div>
					<div class="p-4 space-y-4">
						<div>
							<label class="text-gray-500 text-xs uppercase">From</label>
							<p class="text-white">{selectedMessage.name}</p>
							<p class="text-gray-400 text-sm">{selectedMessage.email}</p>
						</div>
						{#if selectedMessage.subject}
							<div>
								<label class="text-gray-500 text-xs uppercase">Subject</label>
								<p class="text-white">{selectedMessage.subject}</p>
							</div>
						{/if}
						<div>
							<label class="text-gray-500 text-xs uppercase">Message</label>
							<p class="text-gray-300 whitespace-pre-wrap">{selectedMessage.message}</p>
						</div>
						<div>
							<label class="text-gray-500 text-xs uppercase">Received</label>
							<p class="text-gray-400 text-sm">{selectedMessage.created_at}</p>
						</div>
						<div class="pt-4 border-t border-gray-700">
							<a
								href="mailto:{selectedMessage.email}?subject=Re: {selectedMessage.subject || 'Your message'}"
								class="inline-block px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg"
							>
								Reply via Email
							</a>
						</div>
					</div>
				{:else}
					<div class="p-12 text-center">
						<p class="text-gray-400">Select a message to view details</p>
					</div>
				{/if}
			</div>
		</div>
	{/if}
</div>
