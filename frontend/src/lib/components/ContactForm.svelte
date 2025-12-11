<script lang="ts">
	import { sendContactMessage } from '$lib/api';

	let name = $state('');
	let email = $state('');
	let subject = $state('');
	let message = $state('');
	let status = $state<'idle' | 'loading' | 'success' | 'error'>('idle');
	let errorMessage = $state('');

	async function handleSubmit(e: Event) {
		e.preventDefault();
		status = 'loading';
		errorMessage = '';

		try {
			await sendContactMessage({ name, email, subject, message });
			status = 'success';
			name = '';
			email = '';
			subject = '';
			message = '';
		} catch (err) {
			status = 'error';
			errorMessage = err instanceof Error ? err.message : 'Failed to send message';
		}
	}
</script>

<form onsubmit={handleSubmit} class="space-y-6">
	<div class="grid md:grid-cols-2 gap-6">
		<div>
			<label for="name" class="block text-sm font-medium text-gray-300 mb-2">Name</label>
			<input
				type="text"
				id="name"
				bind:value={name}
				required
				class="w-full px-4 py-3 bg-gray-800 border border-gray-700 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-colors"
				placeholder="Your name"
			/>
		</div>
		
		<div>
			<label for="email" class="block text-sm font-medium text-gray-300 mb-2">Email</label>
			<input
				type="email"
				id="email"
				bind:value={email}
				required
				class="w-full px-4 py-3 bg-gray-800 border border-gray-700 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-colors"
				placeholder="your@email.com"
			/>
		</div>
	</div>
	
	<div>
		<label for="subject" class="block text-sm font-medium text-gray-300 mb-2">Subject</label>
		<input
			type="text"
			id="subject"
			bind:value={subject}
			required
			class="w-full px-4 py-3 bg-gray-800 border border-gray-700 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-colors"
			placeholder="What's this about?"
		/>
	</div>
	
	<div>
		<label for="message" class="block text-sm font-medium text-gray-300 mb-2">Message</label>
		<textarea
			id="message"
			bind:value={message}
			required
			rows={5}
			class="w-full px-4 py-3 bg-gray-800 border border-gray-700 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-colors resize-none"
			placeholder="Your message..."
		></textarea>
	</div>
	
	<button
		type="submit"
		disabled={status === 'loading'}
		class="w-full md:w-auto px-8 py-3 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white font-medium rounded-lg transition-colors flex items-center justify-center gap-2"
	>
		{#if status === 'loading'}
			<svg class="animate-spin h-5 w-5" viewBox="0 0 24 24">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" fill="none"/>
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"/>
			</svg>
			Sending...
		{:else}
			Send Message
		{/if}
	</button>
	
	{#if status === 'success'}
		<div class="p-4 bg-green-500/20 border border-green-500/50 rounded-lg text-green-400">
			Thank you! Your message has been sent successfully. I'll get back to you soon.
		</div>
	{/if}
	
	{#if status === 'error'}
		<div class="p-4 bg-red-500/20 border border-red-500/50 rounded-lg text-red-400">
			{errorMessage || 'Failed to send message. Please try again.'}
		</div>
	{/if}
</form>
