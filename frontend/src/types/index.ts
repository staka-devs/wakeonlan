export interface Machine {
	id: number
	name: string
	mac_address: string
	broadcast_address: string
	wol_port: number
	check_host: string | null
	description: string | null
	created_at: string
	updated_at: string
}

export interface CreateMachineRequest {
	name: string
	mac_address: string
	broadcast_address?: string
	wol_port?: number
	check_host?: string | null
	description?: string | null
}

export interface UpdateMachineRequest {
	name?: string
	mac_address?: string
	broadcast_address?: string
	wol_port?: number
	check_host?: string | null
	description?: string | null
}

export interface WakeHistory {
	id: number
	machine_id: number
	machine_name: string
	triggered_at: string
	success: boolean
	note: string | null
}

export interface WakeResponse {
	success: boolean
	message: string
}

export interface StatusResponse {
	online: boolean
	method: string
}
