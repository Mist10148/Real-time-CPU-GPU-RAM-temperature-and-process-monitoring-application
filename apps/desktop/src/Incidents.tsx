import { useState } from 'react'

export type Incident = {
  resource: 'CPU' | 'Memory'
  state: 'active' | 'recovering' | 'resolved' | 'interrupted'
  started_at: string
  last_at: string
  peak_at: string
  peak: number
  duration_seconds: number
}

export function Incidents({entries}: {entries: Incident[]}) {
  const [filter, setFilter] = useState('All')
  const visible = entries.filter(event => filter === 'All' || event.resource === filter)
  return <section className="settings">
    <label>Resource <select value={filter} onChange={e => setFilter(e.target.value)}>
      <option>All</option><option>CPU</option><option>Memory</option>
    </select></label>
    <p>This session only. CPU pressure begins at 90% for 15 seconds. Memory pressure begins at 90% for 30 seconds. Pausing interrupts both rules.</p>
    {!visible.length && <h2>No matching incidents this session</h2>}
    {visible.map(event => <article key={event.resource + event.started_at}>
      <h2>{event.resource} pressure · {event.state}</h2>
      <p>{new Date(event.started_at).toLocaleString()} · {event.duration_seconds.toFixed(1)} s observed</p>
      <p>Peak {event.peak.toFixed(1)}% at {new Date(event.peak_at).toLocaleTimeString()}.
        {' '}{event.resource === 'CPU' ? 'Compare the workload with fewer parallel jobs.' : 'Compare available memory before and after the workload.'}</p>
      <p>Process attribution and baseline comparison are unavailable in this live view.</p>
    </article>)}
  </section>
}
