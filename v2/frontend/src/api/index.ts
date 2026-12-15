const BASE = '/api'

async function get<T>(path: string): Promise<T> {
  const r = await fetch(`${BASE}${path}`)
  if (!r.ok) throw new Error(`${r.status} ${path}`)
  return r.json() as Promise<T>
}

export interface Model {
  model_id: string
  model_name: string
  drive_teeth_json: string
  idler_teeth_1_json: string
  idler_teeth_2_json: string
  layshaft_teeth_json: string
  ratios_json: string
}

export interface TestRun {
  test_run_id: string
  model_id: string
  serial_number: string
  operator_id: string | null
  started_at: string
  finished_at: string | null
  overall_result: string
}

export interface DashboardSummary {
  total_runs: number
  pass_count: number
  fail_count: number
  recent_runs: TestRun[]
}

export interface PlcState {
  state: string
  nvh_cmd: string | null
  serial_number: string | null
  model_id: string | null
}

export const api = {
  health: () => get<{ ok: boolean; version: string }>('/health'),
  models: () => get<Model[]>('/models'),
  testRuns: (model_id?: string) =>
    get<TestRun[]>(`/test-runs${model_id ? `?model_id=${model_id}` : ''}`),
  dashboard: () => get<DashboardSummary>('/dashboard'),
  plcState: () => get<PlcState>('/plc-state'),
}
