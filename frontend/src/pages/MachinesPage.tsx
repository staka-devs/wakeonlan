import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { useState, useEffect } from 'react'
import { toast } from 'sonner'
import { Zap, Wifi, WifiOff, Plus, Pencil, Trash2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
	Table,
	TableBody,
	TableCell,
	TableHead,
	TableHeader,
	TableRow,
} from '@/components/ui/table'
import { machinesApi } from '@/lib/endpoints'
import type { Machine } from '@/types'
import { MachineDialog } from '@/components/machines/MachineDialog'

export function MachinesPage() {
	const qc = useQueryClient()
	const { t } = useTranslation()
	const [dialogOpen, setDialogOpen] = useState(false)
	const [editing, setEditing] = useState<Machine | null>(null)

	const { data: machines = [], isLoading } = useQuery({
		queryKey: ['machines'],
		queryFn: machinesApi.list,
	})

	const wakeMutation = useMutation({
		mutationFn: (id: number) => machinesApi.wake(id),
		onSuccess: (res) => {
			if (res.success) {
				toast.success(t('machines.wakeSuccess'))
			} else {
				toast.error(t('machines.wakeFailed', { message: res.message }))
			}
			qc.invalidateQueries({ queryKey: ['history'] })
		},
		onError: (err) => {
			console.error('wake mutation error:', err)
			toast.error(t('machines.wakeError'))
		},
	})

	const deleteMutation = useMutation({
		mutationFn: (id: number) => machinesApi.delete(id),
		onSuccess: () => {
			toast.success(t('machines.deleteSuccess'))
			qc.invalidateQueries({ queryKey: ['machines'] })
		},
		onError: (err) => {
			console.error('delete mutation error:', err)
			toast.error(t('machines.deleteError'))
		},
	})

	const handleDelete = (machine: Machine) => {
		if (!confirm(t('machines.deleteConfirm', { name: machine.name }))) return
		deleteMutation.mutate(machine.id)
	}

	const [view, setView] = useState<'table' | 'card'>(() => {
		try {
			const saved = localStorage.getItem('machinesView')
			if (saved === 'card' || saved === 'table') {
				return saved as 'card' | 'table'
			}
		} catch (e) {
			console.warn('localStorage read failed:', e)
		}
		return window.innerWidth < 640 ? 'card' : 'table'
	})

	useEffect(() => {
		try {
			localStorage.setItem('machinesView', view)
		} catch (e) {
			console.warn('localStorage write failed:', e)
		}
	}, [view])

	if (isLoading) return <div className="p-8">{t('machines.loading')}</div>

	return (
		<div className="space-y-4">
			<div className="flex items-center justify-between">
				<h1 className="text-2xl font-bold">{t('machines.title')}</h1>
				<div className="flex items-center gap-2">
					<div className="flex items-center gap-1 rounded-md bg-muted/5 p-1">
						<Button
							size="sm"
							variant={view === 'table' ? 'secondary' : 'ghost'}
							onClick={() => setView('table')}
						>
							{t('machines.view.table')}
						</Button>
						<Button
							size="sm"
							variant={view === 'card' ? 'secondary' : 'ghost'}
							onClick={() => setView('card')}
						>
							{t('machines.view.card')}
						</Button>
					</div>
					<Button
						onClick={() => {
							setEditing(null)
							setDialogOpen(true)
						}}
					>
						<Plus className="mr-2 h-4 w-4" />
						{t('machines.addButton')}
					</Button>
				</div>
			</div>

			{view === 'card' ? (
				machines.length === 0 ? (
					<div className="p-4 text-center text-muted-foreground">{t('machines.empty')}</div>
				) : (
					<div className="grid gap-3 sm:grid-cols-1 md:grid-cols-2 lg:grid-cols-3">
						{machines.map((m) => (
							<MobileMachineCard
								key={m.id}
								machine={m}
								onWake={() => wakeMutation.mutate(m.id)}
								onEdit={() => {
									setEditing(m)
									setDialogOpen(true)
								}}
								onDelete={() => handleDelete(m)}
								waking={wakeMutation.isPending}
							/>
						))}
					</div>
				)
			) : (
				<div>
					<Table>
						<TableHeader>
							<TableRow>
								<TableHead>{t('machines.col.name')}</TableHead>
								<TableHead>{t('machines.col.mac')}</TableHead>
								<TableHead>{t('machines.col.broadcast')}</TableHead>
								<TableHead>{t('machines.col.status')}</TableHead>
								<TableHead className="text-right">{t('machines.col.actions')}</TableHead>
							</TableRow>
						</TableHeader>
						<TableBody>
							{machines.map((m) => (
								<MachineRow
									key={m.id}
									machine={m}
									onWake={() => wakeMutation.mutate(m.id)}
									onEdit={() => {
										setEditing(m)
										setDialogOpen(true)
									}}
									onDelete={() => handleDelete(m)}
									waking={wakeMutation.isPending}
								/>
							))}
							{machines.length === 0 && (
								<TableRow>
									<TableCell colSpan={5} className="text-center text-muted-foreground">
										{t('machines.empty')}
									</TableCell>
								</TableRow>
							)}
						</TableBody>
					</Table>
				</div>
			)}

			<MachineDialog
				key={`${editing?.id ?? 'new'}-${String(dialogOpen)}`}
				open={dialogOpen}
				onOpenChange={setDialogOpen}
				machine={editing}
				onSaved={() => qc.invalidateQueries({ queryKey: ['machines'] })}
			/>
		</div>
	)
}

function MachineRow({
	machine,
	onWake,
	onEdit,
	onDelete,
	waking,
}: {
	machine: Machine
	onWake: () => void
	onEdit: () => void
	onDelete: () => void
	waking: boolean
}) {
	const { t } = useTranslation()
	const { data: statusData, refetch: checkStatus } = useQuery({
		queryKey: ['status', machine.id],
		queryFn: () => machinesApi.status(machine.id),
		enabled: machine.check_host !== null,
		refetchInterval: 30_000,
	})

	return (
		<TableRow>
			<TableCell className="font-medium">{machine.name}</TableCell>
			<TableCell className="font-mono text-sm">{machine.mac_address}</TableCell>
			<TableCell className="text-sm text-muted-foreground">{machine.broadcast_address}</TableCell>
			<TableCell>
				{machine.check_host ? (
					statusData ? (
						statusData.online ? (
							<Badge variant="default" className="bg-green-500">
								<Wifi className="mr-1 h-3 w-3" />
								{t('machines.status.online')}
							</Badge>
						) : (
							<Badge variant='secondary'>
								<WifiOff className='mr-1 h-3 w-3' />
								{t('machines.status.offline')}
							</Badge>
						)
					) : (
						<Button variant='ghost' size='sm' onClick={() => checkStatus()}>
							{t('machines.status.check')}
						</Button>
					)
				) : (
					<span className="text-muted-foreground text-sm">—</span>
				)}
			</TableCell>
			<TableCell className="text-right space-x-2">
				<Button size="sm" onClick={onWake} disabled={waking}>
					<Zap className="mr-1 h-3 w-3" />
					Wake
				</Button>
				<Button variant="outline" size="sm" onClick={onEdit}>
					<Pencil className="h-3 w-3" />
				</Button>
				<Button variant="destructive" size="sm" onClick={onDelete}>
					<Trash2 className="h-3 w-3" />
				</Button>
			</TableCell>
		</TableRow>
	)
}

function MobileMachineCard({
	machine,
	onWake,
	onEdit,
	onDelete,
	waking,
}: {
	machine: Machine
	onWake: () => void
	onEdit: () => void
	onDelete: () => void
	waking: boolean
}) {
	const { t } = useTranslation()
	const { data: statusData, refetch: checkStatus } = useQuery({
		queryKey: ['status', machine.id],
		queryFn: () => machinesApi.status(machine.id),
		enabled: !!machine.check_host,
		refetchInterval: 30_000,
	})

	return (
		<div className="p-4 border rounded-md bg-card flex justify-between items-start">
			<div>
				<div className="font-medium">{machine.name}</div>
				<div className="text-sm font-mono">{machine.mac_address}</div>
				<div className="text-sm text-muted-foreground">{machine.broadcast_address}</div>
			</div>
			<div className="flex flex-col items-end space-y-2 min-w-[120px] ml-4">
				<div>
					{machine.check_host ? (
						statusData ? (
							statusData.online ? (
								<Badge variant="default" className="bg-green-500">
									<Wifi className="mr-1 h-3 w-3" />
									{t('machines.status.online')}
								</Badge>
							) : (
								<Badge variant='secondary'>
									<WifiOff className='mr-1 h-3 w-3' />
									{t('machines.status.offline')}
								</Badge>
							)
						) : (
							<Button variant='ghost' size='sm' onClick={() => checkStatus()}>
								{t('machines.status.check')}
							</Button>
						)
					) : (
						<span className="text-muted-foreground text-sm">—</span>
					)}
				</div>
				<div className="flex space-x-2">
					<Button size="sm" onClick={onWake} disabled={waking}>
						<Zap className="mr-1 h-3 w-3" />
						Wake
					</Button>
					<Button variant="outline" size="sm" onClick={onEdit}>
						<Pencil className="h-3 w-3" />
					</Button>
					<Button variant="destructive" size="sm" onClick={onDelete}>
						<Trash2 className="h-3 w-3" />
					</Button>
				</div>
			</div>
		</div>
	)
}
