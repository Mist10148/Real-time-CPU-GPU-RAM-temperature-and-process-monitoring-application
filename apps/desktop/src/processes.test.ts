import { expect, test } from 'vitest'
import { ordered } from './Processes'

const rows = [40, 4, 12].map((pid,i) => {
  const reading = {source: 'test', value: i ? 1 : null, quality: i ? 'ok' : 'denied', unit:'%'} as const
  return {pid, name: 'Build.exe', instance: String(pid), cpu: reading, working_set: reading}
})

test('numeric filter matches only the exact PID', () => {
  expect(ordered(rows,'4','name',false).map(p => p.pid)).toEqual([4])
})

test('restricted measurements sort last in either direction', () => {
  for (const desc of [true,false]) {
    expect(ordered(rows,'bUI','cpu',desc).map(p => p.pid)).toEqual([4,12,40])
  }
})
