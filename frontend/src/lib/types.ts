// Type definitions matching Rust backend models

export interface Profile {
	id: number;
	name: string;
	title: string;
	bio: string;
	email: string;
	phone?: string;
	location?: string;
	github_url?: string;
	linkedin_url?: string;
	twitter_url?: string;
	website_url?: string;
	avatar_url?: string;
	resume_url?: string;
	created_at: string;
	updated_at: string;
}

export interface Project {
	id: number;
	title: string;
	description: string;
	short_description?: string;
	technologies: string;
	category?: string;
	github_url?: string;
	live_url?: string;
	image_url?: string;
	featured: boolean;
	display_order: number;
	created_at: string;
	updated_at: string;
}

export interface Skill {
	id: number;
	name: string;
	category: string;
	proficiency: number;
	icon_url?: string;
	display_order: number;
	created_at?: string;
}

export interface Experience {
	id: number;
	company: string;
	position: string;
	description: string;
	start_date: string;
	end_date?: string;
	is_current: boolean;
	location?: string;
	company_url?: string;
	company_logo_url?: string;
	technologies?: string;
	display_order: number;
	created_at?: string;
}

export interface Education {
	id: number;
	institution: string;
	degree: string;
	field_of_study: string;
	description?: string;
	location?: string;
	start_date: string;
	end_date?: string;
	gpa?: string;
	institution_url?: string;
	institution_logo_url?: string;
	display_order: number;
	created_at?: string;
}

export interface ContactMessage {
	id?: number;
	name: string;
	email: string;
	subject?: string;
	message: string;
	is_read?: boolean;
	created_at?: string;
}

export interface ApiResponse<T> {
	success: boolean;
	data?: T;
	message?: string;
	error?: string;
}

// Admin types
export interface AdminUser {
	id: number;
	username: string;
	email: string;
	role: string;
}

export interface LoginRequest {
	username: string;
	password: string;
}

export interface LoginResponse {
	token: string;
	user: AdminUser;
	expires_in: number;
}

export interface DashboardStats {
	total_projects: number;
	total_skills: number;
	total_experiences: number;
	total_education: number;
	total_messages: number;
	unread_messages: number;
}
