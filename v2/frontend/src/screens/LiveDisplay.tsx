import { useEffect, useRef, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { api } from '../api'

export default function LiveDisplay() {
  const [connected, setConnected] = useState(false)
  const [frames, setFrames] = useState<string[]>([])
  const wsRef = useRef<WebSocket | null>(null)

  const { data: plc } = useQuery({
    queryKey: ['plc-state'],
    queryFn: api.plcState,
    refetchInterval: 2000,
  })

  useEffect(() => {
    const ws = new WebSocket(`ws://${location.host}/live/ws`)
    wsRef.current = ws
    ws.onopen = () => setConnected(true)
    ws.onclose = () => setConnected(false)
    ws.onmessage = (e) =>
      setFrames((prev) => [e.data as string, ...prev].slice(0, 50))
    return () => ws.close()
  }, [])

  return (
    <div>
      <h1 className="text-xl font-bold mb-6">Live Display</h1>

      <div className="flex gap-4 mb-6">
        <div
          className="rounded-lg p-4 flex-1"
          style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
        >
          <div className="text-xs mb-1" style={{ color: 'var(--muted)' }}>WebSocket</div>
          <div
            className="text-sm font-semibold"
            style={{ color: connected ? 'var(--pass)' : 'var(--fail)' }}
          >
            {connected ? 'CONNECTED' : 'DISCONNECTED'}
          </div>
        </div>
        {plc && (
          <div
            className="rounded-lg p-4 flex-1"
            style={{ background: 'var(--surface)', border: '1px solid var(--border)' }}
          >
            <div className="text-xs mb-1" style={{ color: 'var(--muted)' }}>PLC State</div>
            <div className="text-sm font-semibold">{plc.state}</div>
            {plc.serial_number && (
              <div className="text-xs mt-1" style={{ color: 'var(--muted)' }}>
                SN: {plc.serial_number}
              </div>
            )}
          </div>
        )}
      </div>

      <div
        className="rounded p-3 font-mono text-xs overflow-auto"
        style={{
          background: '#0a0b0f',
          border: '1px solid var(--border)',
          maxHeight: '400px',
          color: 'var(--muted)',
        }}
      >
        {frames.length === 0 ? (
          <span>Waiting for frames…</span>
        ) : (
          frames.map((f, i) => <div key={i}>{f}</div>)
        )}
      </div>
    </div>
  )
}
