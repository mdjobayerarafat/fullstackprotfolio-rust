<script lang="ts">
	import { onMount } from 'svelte';
	import { getProfile, getProjects, getSkills, getExperiences } from '$lib/api';
	import type { Profile, Project, Skill, Experience } from '$lib/types';
	
	import Navbar from '$lib/components/Navbar.svelte';
	import Footer from '$lib/components/Footer.svelte';
	import ProjectCard from '$lib/components/ProjectCard.svelte';
	import SkillCard from '$lib/components/SkillCard.svelte';
	import ExperienceCard from '$lib/components/ExperienceCard.svelte';
	import ContactForm from '$lib/components/ContactForm.svelte';

	let profile = $state<Profile | null>(null);
	let projects = $state<Project[]>([]);
	let skills = $state<Skill[]>([]);
	let experiences = $state<Experience[]>([]);
	let loading = $state(true);

	// Group skills by category
	let skillsByCategory = $derived(() => {
		const grouped: Record<string, Skill[]> = {};
		for (const skill of skills) {
			if (!grouped[skill.category]) {
				grouped[skill.category] = [];
			}
			grouped[skill.category].push(skill);
		}
		return grouped;
	});

	onMount(async () => {
		const [profileData, projectsData, skillsData, experiencesData] = await Promise.all([
			getProfile(),
			getProjects(),
			getSkills(),
			getExperiences()
		]);
		
		profile = profileData;
		projects = projectsData;
		skills = skillsData;
		experiences = experiencesData;
		loading = false;
	});
</script>

<svelte:head>
	<title>{profile?.name || 'Portfolio'} - Developer Portfolio</title>
	<meta name="description" content={profile?.bio || 'Welcome to my portfolio'} />
</svelte:head>

<Navbar {profile} />

<main class="pt-16">
	<!-- Hero Section -->
	<section id="about" class="min-h-screen flex items-center justify-center bg-gradient-to-b from-gray-900 via-gray-900 to-gray-800">
		<div class="max-w-6xl mx-auto px-4 py-20 text-center">
			{#if loading}
				<div class="animate-pulse space-y-4">
					<div class="w-32 h-32 bg-gray-700 rounded-full mx-auto"></div>
					<div class="h-10 bg-gray-700 rounded w-64 mx-auto"></div>
					<div class="h-6 bg-gray-700 rounded w-48 mx-auto"></div>
				</div>
			{:else}
				{#if profile?.avatar_url}
					<img 
						src={profile.avatar_url} 
						alt={profile.name}
						class="w-32 h-32 rounded-full mx-auto mb-6 ring-4 ring-blue-500/50 object-cover"
					/>
				{:else}
					<div class="w-32 h-32 rounded-full mx-auto mb-6 bg-gradient-to-br from-blue-500 to-purple-600 flex items-center justify-center ring-4 ring-blue-500/50">
						<span class="text-4xl font-bold text-white">{profile?.name?.charAt(0) || 'P'}</span>
					</div>
				{/if}
				
				<h1 class="text-4xl md:text-6xl font-bold text-white mb-4">
					{profile?.name || 'Welcome'}
				</h1>
				
				<p class="text-xl md:text-2xl text-blue-400 mb-6">
					{profile?.title || 'Developer'}
				</p>
				
				<p class="text-gray-400 max-w-2xl mx-auto mb-8 text-lg leading-relaxed">
					{profile?.bio || 'Passionate about building great software.'}
				</p>
				
				<div class="flex items-center justify-center gap-4">
					<a 
						href="#contact" 
						class="px-6 py-3 bg-blue-600 hover:bg-blue-700 text-white font-medium rounded-lg transition-colors"
					>
						Get in Touch
					</a>
					{#if profile?.resume_url}
						<a 
							href={profile.resume_url} 
							target="_blank"
							rel="noopener noreferrer"
							class="px-6 py-3 border border-gray-600 hover:border-gray-500 text-gray-300 hover:text-white font-medium rounded-lg transition-colors"
						>
							Download Resume
						</a>
					{/if}
				</div>
			{/if}
		</div>
	</section>

	<!-- Projects Section -->
	<section id="projects" class="py-20 bg-gray-800">
		<div class="max-w-6xl mx-auto px-4">
			<h2 class="text-3xl md:text-4xl font-bold text-white mb-4 text-center">Projects</h2>
			<p class="text-gray-400 text-center mb-12 max-w-2xl mx-auto">
				Here are some of my recent projects. Each one represents a unique challenge and learning experience.
			</p>
			
			{#if loading}
				<div class="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
					{#each [1, 2, 3] as _}
						<div class="animate-pulse bg-gray-700 rounded-xl h-80"></div>
					{/each}
				</div>
			{:else if projects.length === 0}
				<p class="text-center text-gray-500">No projects yet. Check back soon!</p>
			{:else}
				<div class="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
					{#each projects as project (project.id)}
						<ProjectCard {project} />
					{/each}
				</div>
			{/if}
		</div>
	</section>

	<!-- Skills Section -->
	<section id="skills" class="py-20 bg-gray-900">
		<div class="max-w-6xl mx-auto px-4">
			<h2 class="text-3xl md:text-4xl font-bold text-white mb-4 text-center">Skills</h2>
			<p class="text-gray-400 text-center mb-12 max-w-2xl mx-auto">
				Technologies and tools I work with on a regular basis.
			</p>
			
			{#if loading}
				<div class="grid md:grid-cols-2 lg:grid-cols-4 gap-4">
					{#each [1, 2, 3, 4, 5, 6, 7, 8] as _}
						<div class="animate-pulse bg-gray-700 rounded-lg h-20"></div>
					{/each}
				</div>
			{:else if skills.length === 0}
				<p class="text-center text-gray-500">Skills coming soon!</p>
			{:else}
				{#each Object.entries(skillsByCategory()) as [category, categorySkills]}
					<div class="mb-8">
						<h3 class="text-xl font-semibold text-white mb-4 capitalize">{category}</h3>
						<div class="grid md:grid-cols-2 lg:grid-cols-4 gap-4">
							{#each categorySkills as skill (skill.id)}
								<SkillCard {skill} />
							{/each}
						</div>
					</div>
				{/each}
			{/if}
		</div>
	</section>

	<!-- Experience Section -->
	<section id="experience" class="py-20 bg-gray-800">
		<div class="max-w-4xl mx-auto px-4">
			<h2 class="text-3xl md:text-4xl font-bold text-white mb-4 text-center">Experience</h2>
			<p class="text-gray-400 text-center mb-12 max-w-2xl mx-auto">
				My professional journey and work experience.
			</p>
			
			{#if loading}
				<div class="space-y-6">
					{#each [1, 2, 3] as _}
						<div class="animate-pulse bg-gray-700 rounded-xl h-40"></div>
					{/each}
				</div>
			{:else if experiences.length === 0}
				<p class="text-center text-gray-500">Experience details coming soon!</p>
			{:else}
				<div class="relative">
					{#each experiences as experience (experience.id)}
						<ExperienceCard {experience} />
					{/each}
				</div>
			{/if}
		</div>
	</section>

	<!-- Contact Section -->
	<section id="contact" class="py-20 bg-gray-900">
		<div class="max-w-2xl mx-auto px-4">
			<h2 class="text-3xl md:text-4xl font-bold text-white mb-4 text-center">Get in Touch</h2>
			<p class="text-gray-400 text-center mb-12">
				Have a question or want to work together? Feel free to reach out!
			</p>
			
			<ContactForm />
		</div>
	</section>
</main>

<Footer {profile} />
