import { useQuery } from '@tanstack/react-query'
import { api } from '../api'

export default function Dashboard() {
  const { data, isLoading } = useQuery({ queryKey: ['dashboard'], queryFn: api.dashboard })

  if (isLoading) return <div style={{ color: 'var(--muted)' }}>Loading…</div>
  if (!data) return <div style={{ color: 'var(--fail)' }}>Error loading dashboard</div>

  const pct = data.total_runs > 0
    ? Math.round((data.pass_count / data.total_runs) * 100)
    : 0

  return (
    <div>
      <h1 className="text-xl font-bold mb-6">Dashboard</h1>
      <div className="flex gap-4 mb-8">
        {[
          { label: 'Total Runs', value: data.total_runs, color: 'var(--text)' },
          { label: 'Pass', value: data.pass_count, color: 'var(--pass)' },
          { label: 'Fail', value: data.fail_count, color: 'var(--fail)' },
          { label: 'Pass Rate', value: `${pct}%`, color: pct >= 90 ? 'var(--pass)' : 'var(--fail)' },
        ].map(({ label, value, color }) => (
          <div
            key={label}
            className="rounded-lg p-4 flex-1"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
          >
            <div className="text-sm mb-1" style={{ color: 'var(--muted)' }}>{label}</div>
            <div className="text-3xl font-bold" style={{ color }}>{value}</div>
          </div>
        ))}
      </div>

      <h2 className="text-base font-semibold mb-3">Recent Runs</h2>
      <table className="w-full text-sm">
        <thead>
          <tr style={{ color: 'var(--muted)', borderBottom: '1px solid var(--border)' }}>
            <th className="text-left pb-2">Serial</th>
            <th className="text-left pb-2">Model</th>
            <th className="text-left pb-2">Date</th>
            <th className="text-left pb-2">Result</th>
          </tr>
        </thead>
        <tbody>
          {data.recent_runs.map((run) => (
            <tr key={run.test_run_id} style={{ borderBottom: '1px solid var(--border)' }}>
              <td className="py-2">{run.serial_number}</td>
              <td className="py-2" style={{ color: 'var(--muted)' }}>{run.model_id}</td>
              <td className="py-2" style={{ color: 'var(--muted)' }}>
                {run.started_at.slice(0, 16)}
              </td>
              <td
                className="py-2 font-semibold"
                style={{ color: run.overall_result === 'PASS' ? 'var(--pass)' : 'var(--fail)' }}
              >
                {run.overall_result}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
