// API client for communicating with the Rust backend

import type { Profile, Project, Skill, Experience, Education, ContactMessage, LoginRequest, LoginResponse, DashboardStats, AdminUser, ApiResponse } from './types';

// Dynamically get API base URL - uses current hostname so it works from any device
function getApiBase(): string {
	if (typeof window !== 'undefined') {
		// In browser: use same hostname as frontend, but port 8080 for backend
		return `http://${window.location.hostname}:8080/api`;
	}
	// SSR fallback
	return 'http://127.0.0.1:8080/api';
}

const API_BASE = getApiBase();

// Token storage
let authToken: string | null = null;

export function setAuthToken(token: string | null) {
	authToken = token;
	if (token) {
		if (typeof localStorage !== 'undefined') {
			localStorage.setItem('auth_token', token);
		}
	} else {
		if (typeof localStorage !== 'undefined') {
			localStorage.removeItem('auth_token');
		}
	}
}

export function getAuthToken(): string | null {
	if (authToken) return authToken;
	if (typeof localStorage !== 'undefined') {
		authToken = localStorage.getItem('auth_token');
	}
	return authToken;
}

export function isAuthenticated(): boolean {
	return !!getAuthToken();
}

async function fetchApi<T>(endpoint: string, options?: RequestInit & { auth?: boolean }): Promise<T> {
	const headers: Record<string, string> = {
		'Content-Type': 'application/json',
	};
	
	// Add auth header if needed
	if (options?.auth !== false) {
		const token = getAuthToken();
		if (token) {
			headers['Authorization'] = `Bearer ${token}`;
		}
	}
	
	const response = await fetch(`${API_BASE}${endpoint}`, {
		headers,
		...options,
	});

	if (!response.ok) {
		if (response.status === 401) {
			setAuthToken(null);
			throw new Error('Unauthorized');
		}
		const error = await response.json().catch(() => ({ error: `HTTP error ${response.status}` }));
		throw new Error(error.error || error.message || `HTTP error ${response.status}`);
	}

	const data = await response.json();
	// Handle wrapped API responses
	if (data && typeof data === 'object' && 'success' in data) {
		if (!data.success) {
			throw new Error(data.error || data.message || 'Request failed');
		}
		return data.data as T;
	}
	return data as T;
}

// ============ AUTH API ============

export async function login(credentials: LoginRequest): Promise<LoginResponse> {
	const response = await fetchApi<LoginResponse>('/auth/login', {
		method: 'POST',
		body: JSON.stringify(credentials),
		auth: false,
	});
	setAuthToken(response.token);
	return response;
}

export async function logout(): Promise<void> {
	try {
		await fetchApi('/auth/logout', { method: 'POST' });
	} finally {
		setAuthToken(null);
	}
}

export async function getCurrentUser(): Promise<AdminUser | null> {
	try {
		return await fetchApi<AdminUser>('/admin/me');
	} catch {
		return null;
	}
}

// Profile API
export async function getProfile(): Promise<Profile | null> {
	try {
		return await fetchApi<Profile>('/profile');
	} catch {
		return null;
	}
}

export async function updateProfile(profile: Partial<Profile>): Promise<Profile> {
	return fetchApi<Profile>('/profile', {
		method: 'PUT',
		body: JSON.stringify(profile),
	});
}

// Projects API
export async function getProjects(): Promise<Project[]> {
	try {
		return await fetchApi<Project[]>('/projects');
	} catch {
		return [];
	}
}

export async function getFeaturedProjects(): Promise<Project[]> {
	try {
		return await fetchApi<Project[]>('/projects/featured');
	} catch {
		return [];
	}
}

export async function getProject(id: number): Promise<Project | null> {
	try {
		return await fetchApi<Project>(`/projects/${id}`);
	} catch {
		return null;
	}
}

export async function createProject(project: Omit<Project, 'id' | 'created_at' | 'updated_at'>): Promise<Project> {
	return fetchApi<Project>('/projects', {
		method: 'POST',
		body: JSON.stringify(project),
	});
}

export async function updateProject(id: number, project: Partial<Project>): Promise<Project> {
	return fetchApi<Project>(`/projects/${id}`, {
		method: 'PUT',
		body: JSON.stringify(project),
	});
}

export async function deleteProject(id: number): Promise<void> {
	await fetchApi(`/projects/${id}`, { method: 'DELETE' });
}

// Skills API
export async function getSkills(): Promise<Skill[]> {
	try {
		return await fetchApi<Skill[]>('/skills');
	} catch {
		return [];
	}
}

export async function getSkillsByCategory(category: string): Promise<Skill[]> {
	try {
		return await fetchApi<Skill[]>(`/skills/category/${encodeURIComponent(category)}`);
	} catch {
		return [];
	}
}

export async function createSkill(skill: Omit<Skill, 'id'>): Promise<Skill> {
	return fetchApi<Skill>('/skills', {
		method: 'POST',
		body: JSON.stringify(skill),
	});
}

export async function updateSkill(id: number, skill: Partial<Skill>): Promise<Skill> {
	return fetchApi<Skill>(`/skills/${id}`, {
		method: 'PUT',
		body: JSON.stringify(skill),
	});
}

export async function deleteSkill(id: number): Promise<void> {
	await fetchApi(`/skills/${id}`, { method: 'DELETE' });
}

// Experience API
export async function getExperiences(): Promise<Experience[]> {
	try {
		return await fetchApi<Experience[]>('/experiences');
	} catch {
		return [];
	}
}

export async function getExperience(id: number): Promise<Experience | null> {
	try {
		return await fetchApi<Experience>(`/experiences/${id}`);
	} catch {
		return null;
	}
}

export async function createExperience(experience: Omit<Experience, 'id'>): Promise<Experience> {
	return fetchApi<Experience>('/experiences', {
		method: 'POST',
		body: JSON.stringify(experience),
	});
}

export async function updateExperience(id: number, experience: Partial<Experience>): Promise<Experience> {
	return fetchApi<Experience>(`/experiences/${id}`, {
		method: 'PUT',
		body: JSON.stringify(experience),
	});
}

export async function deleteExperience(id: number): Promise<void> {
	await fetchApi(`/experiences/${id}`, { method: 'DELETE' });
}

// Contact API
export async function sendContactMessage(message: Omit<ContactMessage, 'id' | 'read' | 'created_at'>): Promise<ContactMessage> {
	return fetchApi<ContactMessage>('/contact', {
		method: 'POST',
		body: JSON.stringify(message),
	});
}

export async function getContactMessages(): Promise<ContactMessage[]> {
	try {
		return await fetchApi<ContactMessage[]>('/contact');
	} catch {
		return [];
	}
}

export async function markMessageAsRead(id: number): Promise<void> {
	await fetchApi(`/contact/${id}/read`, { method: 'PUT' });
}

export async function deleteContactMessage(id: number): Promise<void> {
	await fetchApi(`/contact/${id}`, { method: 'DELETE' });
}

// Health check
export async function healthCheck(): Promise<boolean> {
	try {
		await fetchApi('/health', { auth: false });
		return true;
	} catch {
		return false;
	}
}

// ============ ADMIN API ============

// Dashboard
export async function getDashboardStats(): Promise<DashboardStats> {
	return fetchApi<DashboardStats>('/admin/dashboard');
}

// Admin Users
export async function getAdminUsers(): Promise<AdminUser[]> {
	return fetchApi<AdminUser[]>('/admin/users');
}

export async function createAdminUser(user: { username: string; password: string; email: string; role?: string }): Promise<AdminUser> {
	return fetchApi<AdminUser>('/admin/users', {
		method: 'POST',
		body: JSON.stringify(user),
	});
}

export async function updateAdminUser(id: number, user: Partial<{ username: string; password: string; email: string; role: string }>): Promise<AdminUser> {
	return fetchApi<AdminUser>(`/admin/users/${id}`, {
		method: 'PUT',
		body: JSON.stringify(user),
	});
}

export async function deleteAdminUser(id: number): Promise<void> {
	await fetchApi(`/admin/users/${id}`, { method: 'DELETE' });
}

// Admin Profile
export async function adminCreateProfile(profile: Omit<Profile, 'id' | 'created_at' | 'updated_at'>): Promise<Profile> {
	return fetchApi<Profile>('/admin/profile', {
		method: 'POST',
		body: JSON.stringify(profile),
	});
}

export async function adminUpdateProfile(id: number, profile: Partial<Profile>): Promise<Profile> {
	return fetchApi<Profile>(`/admin/profile/${id}`, {
		method: 'PUT',
		body: JSON.stringify(profile),
	});
}

// Admin Projects
export async function adminCreateProject(project: Omit<Project, 'id' | 'created_at' | 'updated_at'>): Promise<Project> {
	return fetchApi<Project>('/admin/projects', {
		method: 'POST',
		body: JSON.stringify(project),
	});
}

export async function adminUpdateProject(id: number, project: Partial<Project>): Promise<Project> {
	return fetchApi<Project>(`/admin/projects/${id}`, {
		method: 'PUT',
		body: JSON.stringify(project),
	});
}

export async function adminDeleteProject(id: number): Promise<void> {
	await fetchApi(`/admin/projects/${id}`, { method: 'DELETE' });
}

// Admin Skills
export async function adminCreateSkill(skill: Omit<Skill, 'id' | 'created_at'>): Promise<Skill> {
	return fetchApi<Skill>('/admin/skills', {
		method: 'POST',
		body: JSON.stringify(skill),
	});
}

export async function adminUpdateSkill(id: number, skill: Partial<Skill>): Promise<Skill> {
	return fetchApi<Skill>(`/admin/skills/${id}`, {
		method: 'PUT',
		body: JSON.stringify(skill),
	});
}

export async function adminDeleteSkill(id: number): Promise<void> {
	await fetchApi(`/admin/skills/${id}`, { method: 'DELETE' });
}

// Admin Experiences
export async function adminCreateExperience(experience: Omit<Experience, 'id' | 'created_at'>): Promise<Experience> {
	return fetchApi<Experience>('/admin/experiences', {
		method: 'POST',
		body: JSON.stringify(experience),
	});
}

export async function adminUpdateExperience(id: number, experience: Partial<Experience>): Promise<Experience> {
	return fetchApi<Experience>(`/admin/experiences/${id}`, {
		method: 'PUT',
		body: JSON.stringify(experience),
	});
}

export async function adminDeleteExperience(id: number): Promise<void> {
	await fetchApi(`/admin/experiences/${id}`, { method: 'DELETE' });
}

// Admin Education
export async function getEducation(): Promise<Education[]> {
	try {
		return await fetchApi<Education[]>('/education', { auth: false });
	} catch {
		return [];
	}
}

export async function adminCreateEducation(education: Omit<Education, 'id' | 'created_at'>): Promise<Education> {
	return fetchApi<Education>('/admin/education', {
		method: 'POST',
		body: JSON.stringify(education),
	});
}

export async function adminUpdateEducation(id: number, education: Partial<Education>): Promise<Education> {
	return fetchApi<Education>(`/admin/education/${id}`, {
		method: 'PUT',
		body: JSON.stringify(education),
	});
}

export async function adminDeleteEducation(id: number): Promise<void> {
	await fetchApi(`/admin/education/${id}`, { method: 'DELETE' });
}

// Admin Messages
export async function adminGetMessages(): Promise<ContactMessage[]> {
	return fetchApi<ContactMessage[]>('/admin/messages');
}

export async function adminGetUnreadMessages(): Promise<ContactMessage[]> {
	return fetchApi<ContactMessage[]>('/admin/messages/unread');
}

export async function adminMarkMessageRead(id: number): Promise<ContactMessage> {
	return fetchApi<ContactMessage>(`/admin/messages/${id}/read`, {
		method: 'PUT',
	});
}

export async function adminDeleteMessage(id: number): Promise<void> {
	await fetchApi(`/admin/messages/${id}`, { method: 'DELETE' });
}
