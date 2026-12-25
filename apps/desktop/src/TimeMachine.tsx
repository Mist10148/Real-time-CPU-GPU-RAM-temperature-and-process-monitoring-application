import { useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { ArrowLeft, ArrowRight, RefreshCw } from 'lucide-react'
import { date, type Recording } from './Recording'
import { type History, nearest, paths, peakIndex } from './timeline'

const minute = 60_000
const durations = [['15 min',15],['1 hour',60],['24 hours',1440],['7 days',10080]] as const
const percent = (v:number) => v.toFixed(1) + '%'
const time = (ms:number) => new Date(ms).toLocaleTimeString('en-GB')

function Chart({data, metric, at}: {data: History; metric: number; at: number}) {
  const d = useMemo(() => paths(data,metric), [data,metric])
  const x = 1000*(at-data.from_ms)/(data.to_ms-data.from_ms)
  return <svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true">
    {[0,50,100].map(y => <line key={y} y1={y} y2={y} x2="1000" />)}
    <path d={d}/>
    <line className="cursor" x1={x} x2={x} y2="100"/>
  </svg>
}

export function TimeMachine({recording,navigate}: {recording: Recording; navigate: (page:string)=>void}) {
  const [range, selectRange] = useState(() => {
    const to=Date.now()
    return {from:to-60*minute,to}
  })
  const [data, setData] = useState<History | null>()
  const [metric, choose] = useState(0)
  const [index, select] = useState(0)
  const [error, setError] = useState('')
  const [custom, showCustom] = useState(false)
  const [page, setPage] = useState(0)

  useEffect(() => {
    let cancelled=false
    setData(undefined)
    setError('')
    setPage(0)
    invoke<History | null>('query_history',{...range,revision:recording.revision})
      .then(next => {
        if (cancelled) return
        select(Math.max(0,(next?.buckets.length ?? 1)-1))
        setData(next)
      }).catch(() => {
        if (!cancelled) setError('History unavailable. Check storage and refresh.')
      })
    return () => {cancelled=true}
  },[range,recording.revision])

  const row=data?.buckets[index]
  const reading=row?.metrics[metric]
  const peak=data ? peakIndex(data.buckets,metric) : -1
  const at=reading?.peak_ms ?? row?.start_ms ?? range.from
  const span=range.to-range.from
  const resource=metric===0 ? 'CPU' : 'Memory'
  const relative = (minutes:number) => {
    const to=Date.now()
    showCustom(false)
    selectRange({from:to-minutes*minute,to})
  }

  return <div className="history">
    <div className="actions">
      {durations.map(([label,n]) => <button key={n} aria-pressed={!custom && span===n*minute} onClick={() => relative(n)}>{label}</button>)}
      <button aria-expanded={custom} onClick={() => showCustom(!custom)}>Custom</button>
      <button aria-label="Refresh history" onClick={() => custom ? selectRange({...range}) : relative(span/minute)}><RefreshCw/></button>
      <button onClick={() => navigate('Overview')}>Return to live</button>
    </div>
    {custom && <form className="actions" onSubmit={e => {
      e.preventDefault()
      const inputs = new FormData(e.currentTarget)
      const from = Date.parse(String(inputs.get('from')))
      const to = Date.parse(String(inputs.get('to')))
      if (!(to>from && to-from<=10080*minute)) {setError('Select an increasing range up to seven days.');return}
      selectRange({from,to})
    }}>
      <label>From <input required name="from" type="datetime-local"/></label>
      <label>To <input required name="to" type="datetime-local"/></label>
      <button>Apply</button>
    </form>}
    <p>{date(range.from)} – {date(range.to)} · Local time</p>
    {error ? <p role="alert">{error}</p> : data === undefined ? <p>Reading local history…</p> :
      !row || !data ? <section className="settings">
        <h2>{recording.status.oldest_ms ? 'No complete samples in this range' : 'No history yet'}</h2>
        <p>{recording.status.oldest_ms ? 'Try a wider range. Oldest retained reading was ' + date(recording.status.oldest_ms) + '.' :
          recording.status.options.recording ? 'Wait for the first commit, then refresh.' : 'Recording is off. Earlier activity can’t be reconstructed.'}</p>
        <button onClick={() => navigate('Settings')}>History settings</button>
      </section> : <>
      <section className="panel timeline">
        <div className="section-title"><h2>Recorded peaks</h2><span>{data.buckets.length} intervals</span></div>
        {[0,1].map(i => <div className={i===0?'cpu trace':'memory trace'} key={i}>
          <button aria-pressed={i===metric} onClick={() => choose(i)}>
            {i===0?'CPU':'Memory'} <b>{row.metrics[i] ? percent(row.metrics[i]!.peak) : '—'}</b>
          </button>
          <div className="plot" onPointerDown={e => {
            const rect=e.currentTarget.getBoundingClientRect()
            const ms=range.from+span*(e.clientX-rect.left)/rect.width
            choose(i)
            select(nearest(data.buckets,ms))
          }}><Chart data={data} metric={i} at={at}/></div>
        </div>)}
        <div className="scrub">
          <button aria-label="Previous interval" disabled={index===0} onClick={() => select(index-1)}><ArrowLeft/></button>
          <input type="range" aria-label="Recorded interval" aria-valuetext={date(at)} min={0} max={data.buckets.length-1}
            value={index} onChange={e => select(Number(e.target.value))}/>
          <button aria-label="Next interval" disabled={index===data.buckets.length-1} onClick={() => select(index+1)}><ArrowRight/></button>
        </div>
        <div className="inspect actions">
          <button disabled={peak<0} onClick={() => select(peak)}>Jump to {resource} peak</button>
          <button disabled={span<=minute} onClick={() => {
            const radius=Math.floor(span/4)
            showCustom(false)
            selectRange({from:at-radius,to:at+radius})
          }}>Zoom in</button>
          <span>{percent(data.coverage[metric]*100)} coverage · {data.gaps.length} gaps</span>
        </div>
      </section>
      <section className="settings evidence">
        <h2>{resource} · {date(at)}</h2>
        <p>{row.resolution_ms ? row.resolution_ms/1000+' s summary' : 'Recorded sample'} · {time(row.start_ms)} – {time(row.end_ms)}</p>
        {reading ? <>
          <div className="quantities">
            <span>Peak <b>{percent(reading.peak)}</b></span>
            <span>Mean <b>{percent(reading.mean)}</b></span>
            <span>Minimum <b>{percent(reading.min)}</b></span>
            <span>Valid <b>{(reading.valid_ms/1000).toFixed(2)} s</b></span>
          </div>
          <h2>Contributors at peak</h2>
          {reading.leaders.length ? <ol>{reading.leaders.map(l =>
            <li key={l.alias}><span>{l.name || 'Process ' + l.alias.slice(0,8)}</span>
              <b>{metric===0 ? percent(l.value) : (l.value/1048576).toFixed(1)+' MiB'}</b></li>)}</ol>
            : <p>No process evidence for this reading.</p>}
          <p>{metric===0 ? 'CPU is a share of total machine capacity.' : 'Working sets can share memory.'} Activity at the same time does not establish a cause.</p>
        </> : <p>Reading unavailable · {row.quality[metric]}</p>}
        {row.gap && <p>Gap before or within interval · {row.gap}</p>}
      </section>
      <section className="settings">
        <h2>Recorded incidents</h2>
        {!data.incidents.length && <p>No incidents in this range.</p>}
        {data.incidents.slice(page*10,page*10+10).map(event =>
          <button key={event.resource+event.start_ms} onClick={() => {
            choose(event.resource==='CPU'?0:1)
            select(nearest(data.buckets,event.start_ms))
            document.querySelector('.timeline')?.scrollIntoView()
          }}>{date(event.start_ms)} · {event.resource} · {event.state}</button>)}
        {data.incidents.length>10 && <div className="actions">
          <button disabled={!page} onClick={() => setPage(page-1)}>Previous</button>
          <button disabled={(page+1)*10>=data.incidents.length} onClick={() => setPage(page+1)}>Next</button>
        </div>}
        <p>Last commit at query time · {date(data.last_commit_ms)}</p>
      </section>
    </>}
  </div>
}
