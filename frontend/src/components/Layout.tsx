import { Link, Outlet, useLocation } from 'react-router-dom'
import { Server, History, Sun, Moon } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { useTheme } from 'next-themes'

export function Layout() {
	const location = useLocation()
	const { theme, setTheme } = useTheme()

	const navItem = (to: string, label: string, Icon: React.ElementType) => (
		<Link
			to={to}
			className={[
				'flex items-center gap-2 px-3 py-2 rounded-md text-sm font-medium transition-colors',
				location.pathname === to
					? 'bg-primary text-primary-foreground'
					: 'text-muted-foreground hover:bg-accent hover:text-accent-foreground',
			].join(' ')}
		>
			<Icon className="h-4 w-4" />
			{label}
		</Link>
	)

	return (
		<div className="min-h-screen flex flex-col">
			<header className="border-b bg-card">
				<div className="container mx-auto px-4 py-3 md:h-14 flex flex-col md:flex-row md:items-center gap-2 md:gap-6">
					<div className="flex items-center gap-4 w-full">
						<span className="font-bold text-lg">Wake on LAN</span>
						<nav className="flex items-center gap-1 overflow-x-auto md:overflow-visible">
							{navItem('/', 'マシン', Server)}
							{navItem('/history', '履歴', History)}
						</nav>
					</div>
					<div className="mt-2 md:mt-0 md:ml-auto">
						<Button
							variant="ghost"
							size="icon"
							onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
							aria-label="テーマ切替"
						>
							{theme === 'dark' ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
						</Button>
					</div>
				</div>
			</header>
			<main className="container mx-auto px-4 py-6 flex-1">
				<Outlet />
			</main>
		</div>
	)
}
