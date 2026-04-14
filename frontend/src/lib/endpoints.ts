import type {
	CreateMachineRequest,
	Machine,
	StatusResponse,
	UpdateMachineRequest,
	WakeHistory,
	WakeResponse,
} from '@/types'
import { apiClient } from './api'

// ─── Machines ─────────────────────────────────────────────────────────────────

export const machinesApi = {
	list: () =>
		apiClient.get<Machine[]>('/api/machines').then((r) => r.data),

	get: (id: number) =>
		apiClient.get<Machine>(`/api/machines/${id}`).then((r) => r.data),

	create: (req: CreateMachineRequest) =>
		apiClient.post<Machine>('/api/machines', req).then((r) => r.data),

	update: (id: number, req: UpdateMachineRequest) =>
		apiClient.put<Machine>(`/api/machines/${id}`, req).then((r) => r.data),

	delete: (id: number) =>
		apiClient.delete(`/api/machines/${id}`),

	wake: (id: number) =>
		apiClient.post<WakeResponse>(`/api/machines/${id}/wake`).then((r) => r.data),

	status: (id: number) =>
		apiClient.get<StatusResponse>(`/api/machines/${id}/status`).then((r) => r.data),

	history: (id: number) =>
		apiClient
			.get<WakeHistory[]>(`/api/machines/${id}/history`)
			.then((r) => r.data),
}

// ─── History ──────────────────────────────────────────────────────────────────

export const historyApi = {
	list: (limit = 50, offset = 0) =>
		apiClient
			.get<WakeHistory[]>('/api/history', { params: { limit, offset } })
			.then((r) => r.data),
}
