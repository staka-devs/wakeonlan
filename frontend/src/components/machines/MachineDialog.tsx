import { useEffect, useState } from 'react'
import { useMutation } from '@tanstack/react-query'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import {
	Dialog,
	DialogContent,
	DialogHeader,
	DialogTitle,
	DialogFooter,
} from '@/components/ui/dialog'
import { machinesApi } from '@/lib/endpoints'
import type { Machine } from '@/types'

interface Props {
	open: boolean
	onOpenChange: (v: boolean) => void
	machine: Machine | null
	onSaved: () => void
}

export function MachineDialog({ open, onOpenChange, machine, onSaved }: Props) {
	const isEdit = !!machine
	const [form, setForm] = useState({
		name: '',
		mac_address: '',
		broadcast_address: '255.255.255.255',
		wol_port: 9,
		check_host: '',
		description: '',
	})

	useEffect(() => {
		if (machine) {
			setForm({
				name: machine.name,
				mac_address: machine.mac_address,
				broadcast_address: machine.broadcast_address,
				wol_port: machine.wol_port,
				check_host: machine.check_host ?? '',
				description: machine.description ?? '',
			})
		} else {
			setForm({
				name: '',
				mac_address: '',
				broadcast_address: '255.255.255.255',
				wol_port: 9,
				check_host: '',
				description: '',
			})
		}
	}, [machine, open])

	const createMutation = useMutation({
		mutationFn: machinesApi.create,
		onSuccess: () => {
			toast.success('マシンを追加しました')
			onSaved()
			onOpenChange(false)
		},
		onError: () => toast.error('追加に失敗しました'),
	})

	const updateMutation = useMutation({
		mutationFn: ({ id, req }: { id: number; req: Parameters<typeof machinesApi.update>[1] }) =>
			machinesApi.update(id, req),
		onSuccess: () => {
			toast.success('マシンを更新しました')
			onSaved()
			onOpenChange(false)
		},
		onError: () => toast.error('更新に失敗しました'),
	})

	const handleSubmit = (e: React.FormEvent<HTMLFormElement>) => {
		e.preventDefault()
		const payload = {
			name: form.name,
			mac_address: form.mac_address,
			broadcast_address: form.broadcast_address,
			wol_port: Number(form.wol_port),
			check_host: form.check_host || null,
			description: form.description || null,
		}

		if (isEdit) {
			updateMutation.mutate({ id: machine!.id, req: payload })
		} else {
			createMutation.mutate(payload)
		}
	}

	const pending = createMutation.isPending || updateMutation.isPending

	return (
		<Dialog open={open} onOpenChange={onOpenChange}>
			<DialogContent className="sm:max-w-md">
				<DialogHeader>
					<DialogTitle>{isEdit ? 'マシン編集' : 'マシン追加'}</DialogTitle>
				</DialogHeader>
				<form onSubmit={handleSubmit} className="space-y-3">
					<Field label="名前 *" id="name">
						<Input id="name" value={form.name} onChange={(e: React.ChangeEvent<HTMLInputElement>) => setForm({ ...form, name: e.target.value })} required />
					</Field>
					<Field label="MAC アドレス *" id="mac">
						<Input
							id="mac"
							value={form.mac_address}
							onChange={(e: React.ChangeEvent<HTMLInputElement>) => setForm({ ...form, mac_address: e.target.value })}
							placeholder="AA:BB:CC:DD:EE:FF"
							required
						/>
					</Field>
					<Field label="ブロードキャスト" id="bcast">
						<Input
							id="bcast"
							value={form.broadcast_address}
							onChange={(e: React.ChangeEvent<HTMLInputElement>) => setForm({ ...form, broadcast_address: e.target.value })}
						/>
					</Field>
					<Field label="ポート (WoL)" id="wol_port">
						<Input
							id="wol_port"
							type="number"
							value={form.wol_port}
							onChange={(e: React.ChangeEvent<HTMLInputElement>) => setForm({ ...form, wol_port: Number(e.target.value) })}
						/>
					</Field>
					<Field label="確認ホスト (ICMP ping)" id="check_host">
						<Input
							id="check_host"
							value={form.check_host}
							onChange={(e: React.ChangeEvent<HTMLInputElement>) => setForm({ ...form, check_host: e.target.value })}
							placeholder="省略可 (IP またはホスト名)"
						/>
					</Field>
					<Field label="説明" id="desc">
						<Input
							id="desc"
							value={form.description}
							onChange={(e: React.ChangeEvent<HTMLInputElement>) => setForm({ ...form, description: e.target.value })}
						/>
					</Field>
					<DialogFooter>
						<Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
							キャンセル
						</Button>
						<Button type="submit" disabled={pending}>
							{pending ? '保存中...' : isEdit ? '更新' : '追加'}
						</Button>
					</DialogFooter>
				</form>
			</DialogContent>
		</Dialog>
	)
}

function Field({ label, id, children }: { label: string; id: string; children: React.ReactNode }) {
	return (
		<div className="space-y-1">
			<Label htmlFor={id}>{label}</Label>
			{children}
		</div>
	)
}
