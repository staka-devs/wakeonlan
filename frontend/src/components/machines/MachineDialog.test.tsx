import type { ComponentProps } from 'react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'

import type { Machine } from '@/types'
import { MachineDialog } from '@/components/machines/MachineDialog'

const mocks = vi.hoisted(() => ({
	createMock: vi.fn(),
	updateMock: vi.fn(),
	toastSuccessMock: vi.fn(),
	toastErrorMock: vi.fn(),
}))

vi.mock('react-i18next', () => ({
	useTranslation: () => ({
		t: (key: string) => key,
	}),
}))

vi.mock('sonner', () => ({
	toast: {
		success: mocks.toastSuccessMock,
		error: mocks.toastErrorMock,
	},
}))

vi.mock('@/lib/endpoints', () => ({
	machinesApi: {
		create: mocks.createMock,
		update: mocks.updateMock,
	},
}))

function renderDialog(props: ComponentProps<typeof MachineDialog>) {
	const queryClient = new QueryClient({
		defaultOptions: {
			queries: { retry: false },
			mutations: { retry: false },
		},
	})

	return render(
		<QueryClientProvider client={queryClient}>
			<MachineDialog {...props} />
		</QueryClientProvider>,
	)
}

describe('MachineDialog', () => {
	beforeEach(() => {
		mocks.createMock.mockReset()
		mocks.updateMock.mockReset()
		mocks.toastSuccessMock.mockReset()
		mocks.toastErrorMock.mockReset()
	})

	it('submits create payload for new machines', async () => {
		const user = userEvent.setup()
		mocks.createMock.mockResolvedValue({ id: 1 })
		const onSaved = vi.fn()
		const onOpenChange = vi.fn()

		renderDialog({
			open: true,
			onOpenChange,
			machine: null,
			onSaved,
		})

		await user.type(screen.getByLabelText('dialog.field.name'), 'NAS')
		await user.type(screen.getByLabelText('dialog.field.mac'), 'AA:BB:CC:DD:EE:FF')
		await user.type(screen.getByLabelText('dialog.field.checkHost'), 'nas.local')
		await user.click(screen.getByRole('button', { name: 'dialog.button.add' }))

		await waitFor(() => {
			expect(mocks.createMock).toHaveBeenCalled()
			expect(mocks.createMock.mock.calls[0]?.[0]).toEqual({
				name: 'NAS',
				mac_address: 'AA:BB:CC:DD:EE:FF',
				broadcast_address: '255.255.255.255',
				wol_port: 9,
				check_host: 'nas.local',
				description: null,
			})
		})

		await waitFor(() => {
			expect(onSaved).toHaveBeenCalled()
			expect(onOpenChange).toHaveBeenCalledWith(false)
			expect(mocks.toastSuccessMock).toHaveBeenCalledWith('dialog.addSuccess')
		})
	})

	it('prefills and submits update payload for existing machines', async () => {
		const user = userEvent.setup()
		mocks.updateMock.mockResolvedValue({ id: 42 })
		const onSaved = vi.fn()
		const machine: Machine = {
			id: 42,
			name: 'Server',
			mac_address: 'AA:BB:CC:DD:EE:FF',
			broadcast_address: '255.255.255.255',
			wol_port: 9,
			check_host: 'server.local',
			description: 'backend node',
			created_at: '2026-04-15T00:00:00Z',
			updated_at: '2026-04-15T00:00:00Z',
		}

		renderDialog({
			open: true,
			onOpenChange: vi.fn(),
			machine,
			onSaved,
		})

		expect(screen.getByDisplayValue('Server')).toBeInTheDocument()
		expect(screen.getByDisplayValue('server.local')).toBeInTheDocument()

		await user.clear(screen.getByLabelText('dialog.field.description'))
		await user.type(screen.getByLabelText('dialog.field.description'), 'updated description')
		await user.click(screen.getByRole('button', { name: 'dialog.button.update' }))

		await waitFor(() => {
			expect(mocks.updateMock).toHaveBeenCalledWith(42, {
				name: 'Server',
				mac_address: 'AA:BB:CC:DD:EE:FF',
				broadcast_address: '255.255.255.255',
				wol_port: 9,
				check_host: 'server.local',
				description: 'updated description',
			})
		})

		await waitFor(() => {
			expect(onSaved).toHaveBeenCalled()
			expect(mocks.toastSuccessMock).toHaveBeenCalledWith('dialog.updateSuccess')
		})
	})
})