import { Navigate, Route, Routes } from 'react-router-dom'
import { MachinesPage } from '@/pages/MachinesPage'
import { HistoryPage } from '@/pages/HistoryPage'
import { Toaster } from '@/components/ui/sonner'
import { Layout } from '@/components/Layout'

export default function App() {
  return (
    <>
      <Routes>
        <Route path="/" element={<Layout />}>
          <Route index element={<MachinesPage />} />
          <Route path="history" element={<HistoryPage />} />
        </Route>
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
      <Toaster richColors />
    </>
  )
}
