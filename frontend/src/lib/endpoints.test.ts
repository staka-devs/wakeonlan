import { beforeEach, describe, expect, it, vi } from 'vitest'

const apiMocks = vi.hoisted(() => ({
	getMock: vi.fn(),
	postMock: vi.fn(),
	putMock: vi.fn(),
	deleteMock: vi.fn(),
}))

vi.mock('@/lib/api', () => ({
	apiClient: {
		get: apiMocks.getMock,
		post: apiMocks.postMock,
		put: apiMocks.putMock,
		delete: apiMocks.deleteMock,
	},
}))

import { historyApi, machinesApi } from '@/lib/endpoints'

describe('endpoints', () => {
	beforeEach(() => {
		apiMocks.getMock.mockReset()
		apiMocks.postMock.mockReset()
		apiMocks.putMock.mockReset()
		apiMocks.deleteMock.mockReset()
	})

	it('machinesApi.list fetches machine list', async () => {
		apiMocks.getMock.mockResolvedValue({ data: [{ id: 1, name: 'NAS' }] })

		const result = await machinesApi.list()

		expect(apiMocks.getMock).toHaveBeenCalledWith('/api/machines')
		expect(result).toEqual([{ id: 1, name: 'NAS' }])
	})

	it('machinesApi.update sends update payload', async () => {
		apiMocks.putMock.mockResolvedValue({ data: { id: 7, name: 'Updated' } })

		const payload = { name: 'Updated', check_host: 'updated.local' }
		const result = await machinesApi.update(7, payload)

		expect(apiMocks.putMock).toHaveBeenCalledWith('/api/machines/7', payload)
		expect(result).toEqual({ id: 7, name: 'Updated' })
	})

	it('historyApi.list forwards pagination params', async () => {
		apiMocks.getMock.mockResolvedValue({ data: [{ id: 1, machine_id: 2 }] })

		const result = await historyApi.list(25, 5)

		expect(apiMocks.getMock).toHaveBeenCalledWith('/api/history', {
			params: { limit: 25, offset: 5 },
		})
		expect(result).toEqual([{ id: 1, machine_id: 2 }])
	})

	it('machinesApi.delete delegates to api client', async () => {
		apiMocks.deleteMock.mockResolvedValue({})

		await machinesApi.delete(3)

		expect(apiMocks.deleteMock).toHaveBeenCalledWith('/api/machines/3')
	})
})