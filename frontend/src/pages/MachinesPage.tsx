import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { useState, useEffect } from 'react'
import { toast } from 'sonner'
import { Zap, Wifi, WifiOff, Plus, Pencil, Trash2 } from 'lucide-react'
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
				toast.success('WoL パケットを送信しました')
			} else {
				toast.error(`送信失敗: ${res.message}`)
			}
			qc.invalidateQueries({ queryKey: ['history'] })
		},
		onError: () => toast.error('送信エラー'),
	})

	const deleteMutation = useMutation({
		mutationFn: (id: number) => machinesApi.delete(id),
		onSuccess: () => {
			toast.success('マシンを削除しました')
			qc.invalidateQueries({ queryKey: ['machines'] })
		},
		onError: () => toast.error('削除エラー'),
	})

	const handleDelete = (machine: Machine) => {
		if (!confirm(`「${machine.name}」を削除しますか？`)) return
		deleteMutation.mutate(machine.id)
	}

	// view: 'table' | 'card'
	const [view, setView] = useState<'table' | 'card'>('table')

	useEffect(() => {
		try {
			const saved = localStorage.getItem('machinesView')
			if (saved === 'card' || saved === 'table') {
				setView(saved as 'card' | 'table')
				return
			}
		} catch (e) {
			// ignore
		}
		// default: mobile prefers cards
		if (window.innerWidth < 640) setView('card')
	}, [])

	useEffect(() => {
		try {
			localStorage.setItem('machinesView', view)
		} catch (e) {
			// ignore
		}
	}, [view])

	if (isLoading) return <div className="p-8">読み込み中...</div>

	return (
		<div className="space-y-4">
			<div className="flex items-center justify-between">
				<h1 className="text-2xl font-bold">マシン管理</h1>
				<div className="flex items-center gap-2">
					<div className="flex items-center gap-1 rounded-md bg-muted/5 p-1">
						<Button
							size="sm"
							variant={view === 'table' ? 'secondary' : 'ghost'}
							onClick={() => setView('table')}
						>
							表
						</Button>
						<Button
							size="sm"
							variant={view === 'card' ? 'secondary' : 'ghost'}
							onClick={() => setView('card')}
						>
							カード
						</Button>
					</div>
					<Button
						onClick={() => {
							setEditing(null)
							setDialogOpen(true)
						}}
					>
						<Plus className="mr-2 h-4 w-4" />
						マシン追加
					</Button>
				</div>
			</div>

			{view === 'card' ? (
				// Card/grid view
				machines.length === 0 ? (
					<div className="p-4 text-center text-muted-foreground">マシンが登録されていません</div>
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
				// Table view
				<div>
					<Table>
						<TableHeader>
							<TableRow>
								<TableHead>名前</TableHead>
								<TableHead>MAC アドレス</TableHead>
								<TableHead>ブロードキャスト</TableHead>
								<TableHead>ステータス</TableHead>
								<TableHead className="text-right">操作</TableHead>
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
										マシンが登録されていません
									</TableCell>
								</TableRow>
							)}
						</TableBody>
					</Table>
				</div>
			)}

			<MachineDialog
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
	const { data: statusData, refetch: checkStatus } = useQuery({
		queryKey: ['status', machine.id],
		queryFn: () => machinesApi.status(machine.id),
		enabled: !!machine.check_host, // check_host が設定されているマシンのみ自動実行
		refetchInterval: 30_000,       // 30秒ごとに自動更新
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
								オンライン
							</Badge>
						) : (
							<Badge variant="secondary">
								<WifiOff className="mr-1 h-3 w-3" />
								オフライン
							</Badge>
						)
					) : (
						<Button variant="ghost" size="sm" onClick={() => checkStatus()}>
							確認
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
									オンライン
								</Badge>
							) : (
								<Badge variant="secondary">
									<WifiOff className="mr-1 h-3 w-3" />
									オフライン
								</Badge>
							)
						) : (
							<Button variant="ghost" size="sm" onClick={() => checkStatus()}>
								確認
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
