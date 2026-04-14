import { useState } from 'react'

interface AuthUser {
	user_id: number
	username: string
}

export function useAuth() {
	const getUser = (): AuthUser | null => {
		try {
			const raw = localStorage.getItem('user')
			return raw ? (JSON.parse(raw) as AuthUser) : null
		} catch {
			return null
		}
	}

	const [user, setUser] = useState<AuthUser | null>(getUser)

	const login = (token: string, u: AuthUser) => {
		localStorage.setItem('token', token)
		localStorage.setItem('user', JSON.stringify(u))
		setUser(u)
	}

	const logout = () => {
		localStorage.removeItem('token')
		localStorage.removeItem('user')
		setUser(null)
	}

	const isAuthenticated = !!user && !!localStorage.getItem('token')

	return { user, isAuthenticated, login, logout }
}
