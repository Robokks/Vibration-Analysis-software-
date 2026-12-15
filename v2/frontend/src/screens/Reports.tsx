import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { api } from '../api'

export default function Reports() {
  const [selectedModel, setSelectedModel] = useState('')
  const [selectedRun, setSelectedRun] = useState('')

  const { data: models } = useQuery({ queryKey: ['models'], queryFn: api.models })
  const { data: runs } = useQuery({
    queryKey: ['test-runs', selectedModel],
    queryFn: () => api.testRuns(selectedModel || undefined),
    enabled: true,
  })

  return (
    <div>
      <h1 className="text-xl font-bold mb-6">Reports</h1>

      {/* Cascade filter */}
      <div className="flex gap-4 mb-6">
        <div>
          <label className="text-xs mb-1 block" style={{ color: 'var(--muted)' }}>Model</label>
          <select
            value={selectedModel}
            onChange={(e) => { setSelectedModel(e.target.value); setSelectedRun('') }}
            className="rounded px-3 py-2 text-sm"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: 'var(--text)' }}
          >
            <option value="">All models</option>
            {models?.map((m) => (
              <option key={m.model_id} value={m.model_id}>{m.model_name}</option>
            ))}
          </select>
        </div>
        <div>
          <label className="text-xs mb-1 block" style={{ color: 'var(--muted)' }}>Test Run</label>
          <select
            value={selectedRun}
            onChange={(e) => setSelectedRun(e.target.value)}
            className="rounded px-3 py-2 text-sm"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)', color: 'var(--text)' }}
          >
            <option value="">Select run…</option>
            {runs?.map((r) => (
              <option key={r.test_run_id} value={r.test_run_id}>
                {r.serial_number} — {r.started_at.slice(0, 10)} — {r.overall_result}
              </option>
            ))}
          </select>
        </div>
      </div>

      {selectedRun ? (
        <ReportTabs runId={selectedRun} />
      ) : (
        <div style={{ color: 'var(--muted)' }}>Select a test run to view its report.</div>
      )}
    </div>
  )
}

function ReportTabs({ runId }: { runId: string }) {
  const [tab, setTab] = useState<'consolidated' | 'detailed' | 'code'>('consolidated')

  return (
    <div>
      <div className="flex gap-2 mb-4">
        {(['consolidated', 'detailed', 'code'] as const).map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className="px-4 py-2 rounded text-sm capitalize"
            style={{
              background: tab === t ? 'var(--accent)' : 'var(--surface)',
              border: '1px solid var(--border)',
              color: tab === t ? '#fff' : 'var(--muted)',
            }}
          >
            {t === 'code' ? 'Code Result' : t.charAt(0).toUpperCase() + t.slice(1)}
          </button>
        ))}
      </div>
      <div
        className="p-4 rounded"
        style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
      >
        <div style={{ color: 'var(--muted)' }}>
          Run ID: {runId} — {tab} tab (charts coming soon)
        </div>
      </div>
    </div>
  )
}
