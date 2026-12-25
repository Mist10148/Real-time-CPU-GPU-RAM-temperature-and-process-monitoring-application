import { expect, test } from 'vitest'
import { append, display, segments, type Snapshot } from './telemetry'

function point(sequence: number, value: number | null = 10, session = 'a'): Snapshot {
  const reading = { value, quality: value === null ? 'warming_up' : 'ok', source: 'test', unit: '%' } as const
  return {session, sequence, observed_at: new Date(sequence * 1000).toISOString(),
    cpu: reading, memory: reading, total: reading, available: reading, used: reading}
}

test('never draws across a gap, restart, or unavailable reading', () => {
  const samples = [point(1), point(2), point(4), point(5, null), point(6), point(7, 2, 'b')]
  expect(segments(samples, 'cpu').map(s => s.length)).toEqual([2, 1, 1, 1])
})

test('retains one minute, ignores duplicates and resets on clock reversal', () => {
  let data: Snapshot[] = []
  for (let i = 0; i < 80; i++) data = append(data, point(i))
  expect(data).toHaveLength(61)
  expect(append(data, point(79))).toBe(data)
  expect(append(data, point(0))).toHaveLength(1)
})

test('distinguishes zero, warming up and binary units', () => {
  expect(display(point(1, 0).cpu)).toBe('0.0%')
  expect(display(point(1, null).cpu)).toBe('Warming up')
  expect(display({...point(1, 2 ** 30).cpu, unit: 'B'})).toBe('1.0 GiB')
})

test('scales byte rates using binary units', () => {
  const rate = {...point(1, 1024).cpu, unit:'B/s'}
  expect(display(rate)).toBe('1.0 KiB/s')
  expect(display({...rate, value: 4194304})).toBe('4.0 MiB/s')
})
