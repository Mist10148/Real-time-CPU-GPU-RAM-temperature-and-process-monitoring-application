import { useEffect, useRef, useState } from 'react'
import { ArrowDown, ArrowUp, Search } from 'lucide-react'
import { display, type Reading } from './telemetry'

export type ProcessRow = {
  pid: number
  name: string
  instance: string | null
  cpu: Reading
  working_set: Reading
}

const labels = {name:'Process', pid:'PID', cpu:'CPU', working_set:'Working set'}
type Column = keyof typeof labels

export function ordered(rows: ProcessRow[], query: string, column: Column, desc: boolean) {
  const term = query.trim().toLowerCase()
  const value = (p: ProcessRow) => column === 'name' ? p.name.toLowerCase()
    : column === 'pid' ? p.pid : p[column].value
  return rows.filter(row => /^\d+$/.test(term)
    ? String(row.pid) === term : row.name.toLowerCase().includes(term)).sort((a,b) => {
    const x = value(a), y = value(b)
    if (x === y) return a.pid - b.pid
    if (x === null) return 1
    if (y === null) return -1
    return (x < y ? -1 : 1) * (desc ? -1 : 1)
  })
}

function memory(r: Reading) {
  return r.value === null ? display(r) : (r.value/2**20).toFixed(1) + ' MiB'
}

export function Processes({rows, paused, error}: {
  rows: ProcessRow[] | null; paused: boolean; error: boolean
}) {
  const [query, search] = useState('')
  const [column, sort] = useState<Column>('cpu')
  const [desc, reverse] = useState(true)
  const [chosen, choose] = useState<ProcessRow>()
  const input = useRef<HTMLInputElement>(null)
  useEffect(() => {
    function focus(e: KeyboardEvent) {
      if (e.ctrlKey && e.key === 'f') { e.preventDefault(); input.current?.focus() }
      if (e.key === 'Escape') choose(undefined)
    }
    window.addEventListener('keydown', focus)
    return () => window.removeEventListener('keydown', focus)
  }, [])
  if (error) return <p role="alert">Can’t read processes. The list will retry on the next sample.</p>
  if (!rows) return <p>{paused ? 'Resume sampling to load processes.' : 'Reading processes…'}</p>
  const filtered = ordered(rows,query,column,desc)
  const current = chosen && rows.find(row => row.instance === chosen.instance)
  const Direction = desc ? ArrowDown : ArrowUp
  return <section className="processes">
    <div className="search">
      <Search/><input ref={input} type="search" aria-label="Filter by name or exact PID"
        placeholder="Name or exact PID" value={query} onChange={e => search(e.target.value)}/>
      <span>{filtered.length} of {rows.length}</span>
    </div>
    {chosen && <div className="detail">
      <b>{chosen.name}</b> PID {chosen.pid}
      <span>{current ? display(current.cpu) + ' CPU · ' + memory(current.working_set) :
        rows.some(p => p.pid === chosen.pid && !p.instance) ? 'Access unavailable' : 'Exited'}</span>
      <button onClick={() => choose(undefined)}>Close</button>
    </div>}
    {!filtered.length ? <p>No matching processes. <button onClick={() => search('')}>Clear filter</button></p> :
    <table>
      <thead><tr>{(Object.keys(labels) as Column[]).map(key =>
        <th key={key} aria-sort={column === key ? desc ? 'descending' : 'ascending' : undefined}>
          <button onClick={() => {
            reverse(key === column ? !desc : key === 'cpu' || key === 'working_set')
            sort(key)
          }}>{labels[key]}{column === key && <Direction/>}</button>
        </th>)}</tr></thead>
      <tbody>{filtered.map(row => <tr key={row.instance ?? row.pid}
        className={current === row ? 'selected' : undefined}>
        <td>{row.instance ? <button title={row.name} onClick={() => choose(row)}>{row.name}</button> : row.name}</td>
        <td>{row.pid}</td><td>{display(row.cpu)}</td><td>{memory(row.working_set)}</td>
      </tr>)}</tbody>
    </table>}
  </section>
}
