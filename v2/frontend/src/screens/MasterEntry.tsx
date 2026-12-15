import { useQuery } from '@tanstack/react-query'
import { api } from '../api'

export default function MasterEntry() {
  const { data: models, isLoading } = useQuery({ queryKey: ['models'], queryFn: api.models })

  return (
    <div>
      <h1 className="text-xl font-bold mb-6">Master Entry</h1>
      {isLoading && <div style={{ color: 'var(--muted)' }}>Loading models…</div>}
      <div className="mb-4">
        <table className="w-full text-sm">
          <thead>
            <tr style={{ color: 'var(--muted)', borderBottom: '1px solid var(--border)' }}>
              <th className="text-left pb-2">Model ID</th>
              <th className="text-left pb-2">Name</th>
              <th className="text-left pb-2">Drive Teeth</th>
            </tr>
          </thead>
          <tbody>
            {models?.map((m) => (
              <tr key={m.model_id} style={{ borderBottom: '1px solid var(--border)' }}>
                <td className="py-2">{m.model_id}</td>
                <td className="py-2">{m.model_name}</td>
                <td className="py-2" style={{ color: 'var(--muted)' }}>{m.drive_teeth_json}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div style={{ color: 'var(--muted)', fontSize: '0.875rem' }}>
        Create / edit model dialogs — coming soon.
      </div>
    </div>
  )
}
