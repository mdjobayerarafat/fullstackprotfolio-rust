import { writable, derived } from 'svelte/store';
import type { AdminUser } from '../types';
import { getAuthToken, setAuthToken, getCurrentUser, login as apiLogin, logout as apiLogout } from '../api';

interface AuthState {
	user: AdminUser | null;
	loading: boolean;
	error: string | null;
}

function createAuthStore() {
	const { subscribe, set, update } = writable<AuthState>({
		user: null,
		loading: true,
		error: null,
	});

	return {
		subscribe,
		
		async init() {
			const token = getAuthToken();
			if (token) {
				try {
					const user = await getCurrentUser();
					update(state => ({ ...state, user, loading: false }));
				} catch {
					setAuthToken(null);
					update(state => ({ ...state, user: null, loading: false }));
				}
			} else {
				update(state => ({ ...state, loading: false }));
			}
		},

		async login(username: string, password: string) {
			update(state => ({ ...state, loading: true, error: null }));
			try {
				const response = await apiLogin({ username, password });
				update(state => ({ ...state, user: response.user, loading: false }));
				return response;
			} catch (e) {
				const message = e instanceof Error ? e.message : 'Login failed';
				update(state => ({ ...state, error: message, loading: false }));
				throw e;
			}
		},

		async logout() {
			try {
				await apiLogout();
			} finally {
				set({ user: null, loading: false, error: null });
			}
		},

		clearError() {
			update(state => ({ ...state, error: null }));
		},
	};
}

export const auth = createAuthStore();
export const isAuthenticated = derived(auth, $auth => $auth.user !== null);
export const currentUser = derived(auth, $auth => $auth.user);
