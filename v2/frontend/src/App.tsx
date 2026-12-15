import { useState } from 'react'
import Dashboard from './screens/Dashboard'
import Reports from './screens/Reports'
import MasterEntry from './screens/MasterEntry'
import Calibration from './screens/Calibration'
import LiveDisplay from './screens/LiveDisplay'

type Screen = 'dashboard' | 'reports' | 'master' | 'calibration' | 'live'

const NAV: { id: Screen; label: string }[] = [
  { id: 'dashboard', label: 'Dashboard' },
  { id: 'reports', label: 'Reports' },
  { id: 'master', label: 'Master Entry' },
  { id: 'calibration', label: 'Calibration' },
  { id: 'live', label: 'Live Display' },
]

export default function App() {
  const [screen, setScreen] = useState<Screen>('dashboard')

  return (
    <div className="flex h-screen">
      <nav
        className="w-48 flex-shrink-0 flex flex-col gap-1 p-4"
        style={{ background: 'var(--surface)', borderRight: '1px solid var(--border)' }}
      >
        <div className="text-sm font-bold mb-4" style={{ color: 'var(--accent)' }}>
          NVH Analyzer
        </div>
        {NAV.map(({ id, label }) => (
          <button
            key={id}
            onClick={() => setScreen(id)}
            className="text-left px-3 py-2 rounded text-sm"
            style={{
              background: screen === id ? 'var(--accent)' : 'transparent',
              color: screen === id ? '#fff' : 'var(--muted)',
            }}
          >
            {label}
          </button>
        ))}
      </nav>
      <main className="flex-1 overflow-auto p-6">
        {screen === 'dashboard' && <Dashboard />}
        {screen === 'reports' && <Reports />}
        {screen === 'master' && <MasterEntry />}
        {screen === 'calibration' && <Calibration />}
        {screen === 'live' && <LiveDisplay />}
      </main>
    </div>
  )
}
