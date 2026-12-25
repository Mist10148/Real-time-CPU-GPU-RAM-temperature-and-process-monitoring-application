export type Reading = {
  value: number | null
  quality: 'ok' | 'warming_up' | 'denied' | 'unsupported' | 'error' | 'stale'
  source: string
  unit: string
}

export type ActivityReadings = {
  disk_read: Reading
  disk_write: Reading
  received: Reading
  sent: Reading
  volumes: {
    value: {drive: string; total: Reading; free: Reading}[] | null
  }
  volumes_observed_at: string
}

export type Snapshot = {
  activity?: ActivityReadings
  session: string
  sequence: number
  observed_at: string
  cpu: Reading
  memory: Reading
  available: Reading
  used: Reading
  total: Reading
}

export type Frame = { paused: boolean; latest: Snapshot | null }

export const timestamp = (s: Snapshot) => Date.parse(s.observed_at)
export const identity = (s: Snapshot) => s.session + ':' + s.sequence

export function append(samples: Snapshot[], next: Snapshot) {
  const last = samples.at(-1)
  if (last && identity(last) === identity(next)) return samples
  if (last && timestamp(next) < timestamp(last)) return [next]
  return [...samples.filter(s => timestamp(next) - timestamp(s) <= 60000), next].slice(-61)
}

export const xPosition = (s: Snapshot, end: number) =>
  1000 * (1 - (end - timestamp(s)) / 60000)

export function segments(samples: Snapshot[], key: 'cpu' | 'memory') {
  const end = timestamp(samples[samples.length - 1])
  const lines: string[][] = []
  let previous: Snapshot | undefined
  for (const sample of samples) {
    const value = sample[key].value
    if (value === null) {
      previous = undefined
      continue
    }
    if (!previous || previous.session !== sample.session ||
        previous.sequence + 1 !== sample.sequence ||
        timestamp(sample) - timestamp(previous) > 2000) lines.push([])
    lines[lines.length - 1].push(xPosition(sample, end) + ',' + (100 - value))
    previous = sample
  }
  return lines
}

export function display(reading: Reading, digits = 1) {
  if (reading.value === null) return {
    warming_up: 'Warming up', denied: 'Access denied', error: 'Unavailable',
    unsupported: 'Unsupported', stale: 'Stale', ok: 'Unavailable'
  }[reading.quality]
  if (reading.unit === 'B') return (reading.value / 2 ** 30).toFixed(digits) + ' GiB'
  if (reading.unit === 'B/s') {
    if (reading.value >= 2 ** 20) return (reading.value / 2 ** 20).toFixed(digits) + ' MiB/s'
    if (reading.value >= 1024) return (reading.value / 1024).toFixed(digits) + ' KiB/s'
    return reading.value.toFixed(0) + ' B/s'
  }
  return reading.value.toFixed(digits) + '%'
}
