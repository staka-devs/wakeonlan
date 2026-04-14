import { useQuery } from '@tanstack/react-query'
import { Badge } from '@/components/ui/badge'
import {
	Table,
	TableBody,
	TableCell,
	TableHead,
	TableHeader,
	TableRow,
} from '@/components/ui/table'
import { historyApi } from '@/lib/endpoints'

export function HistoryPage() {
	const { data: history = [], isLoading } = useQuery({
		queryKey: ['history'],
		queryFn: () => historyApi.list(100),
		refetchInterval: 30_000,
	})

	if (isLoading) return <div className="p-8">読み込み中...</div>

	return (
		<div className="space-y-4">
			<h1 className="text-2xl font-bold">実行履歴</h1>

			{/* Mobile: stacked history */}
			<div className="sm:hidden space-y-3">
				{history.length === 0 ? (
					<div className="p-4 text-center text-muted-foreground">履歴がありません</div>
				) : (
					history.map((h) => (
						<div key={h.id} className="p-4 border rounded-md bg-card">
							<div className="text-sm text-muted-foreground">{new Date(h.triggered_at).toLocaleString('ja-JP')}</div>
							<div className="font-medium mt-1">{h.machine_name}</div>
							<div className="mt-2">
								{h.success ? (
									<Badge variant="default" className="bg-green-500">成功</Badge>
								) : (
									<Badge variant="destructive">失敗</Badge>
								)}
							</div>
						</div>
					))
				)}
			</div>

			{/* Desktop: table */}
			<div className="hidden sm:block">
				<Table>
					<TableHeader>
						<TableRow>
							<TableHead>日時</TableHead>
							<TableHead>マシン</TableHead>

							<TableHead>結果</TableHead>
						</TableRow>
					</TableHeader>
					<TableBody>
						{history.map((h) => (
							<TableRow key={h.id}>
								<TableCell className="text-sm text-muted-foreground whitespace-nowrap">
									{new Date(h.triggered_at).toLocaleString('ja-JP')}
								</TableCell>
								<TableCell className="font-medium">{h.machine_name}</TableCell>
								<TableCell>
									{h.success ? (
										<Badge variant="default" className="bg-green-500">成功</Badge>
									) : (
										<Badge variant="destructive">失敗</Badge>
									)}
								</TableCell>
							</TableRow>
						))}
						{history.length === 0 && (
							<TableRow>
								<TableCell colSpan={3} className="text-center text-muted-foreground">
									履歴がありません
								</TableCell>
							</TableRow>
						)}
					</TableBody>
				</Table>
			</div>
		</div>
	)
}
