export type Leader = { alias: string; name: string | null; value: number }
export type Metric = { peak: number; mean: number; min: number; peak_ms: number; valid_ms: number; leaders: Leader[] }
export type Bucket = {
  start_ms: number
  end_ms: number
  resolution_ms: number
  quality: string[]
  gap: string | null
  metrics: (Metric | null)[]
}
export type History = {
  from_ms: number
  to_ms: number
  coverage: number[]
  buckets: Bucket[]
  last_commit_ms: number | null
  gaps: {start_ms:number; end_ms:number; reason:string}[]
  incidents: {start_ms:number; end_ms:number; resource:string; state:string}[]
}

export function peakIndex(rows: Bucket[], metric: number) {
  let index = -1
  rows.forEach((row,i) => {
    const m = row.metrics[metric]
    if (m && (index < 0 || m.peak > rows[index].metrics[metric]!.peak)) index = i
  })
  return index
}

export function nearest(rows: Bucket[], ms: number) {
  const index = rows.findIndex(b => b.end_ms > ms)
  return index < 0 ? rows.length - 1 : index
}

export function paths(data: History, metric: number) {
  let previous = -1
  const lines: string[] = []
  const x = (ms: number) => 1000 * (ms-data.from_ms)/(data.to_ms-data.from_ms)
  for (const row of data.buckets) {
    const m = row.metrics[metric]
    if (!m) { previous = -1; continue }
    const move = previous !== row.start_ms || row.gap || m.valid_ms < row.end_ms-row.start_ms
    const point = x(m.peak_ms) + ',' + (100 - m.peak)
    if (move || !lines.length) lines.push('M' + point + 'h0.1')
    else lines[lines.length - 1] += 'L' + point
    previous = m.valid_ms < row.end_ms-row.start_ms ? -1 : row.end_ms
  }
  return lines.join(' ')
}
