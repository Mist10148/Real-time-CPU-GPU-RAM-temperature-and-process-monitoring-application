import { useState } from 'react'
import { Cpu, MemoryStick, ArrowLeft, ArrowRight, HardDrive, Network } from 'lucide-react'
import { display, identity, segments, timestamp, xPosition, type Snapshot } from './telemetry'

export function clock(s: Snapshot) {
  return new Date(timestamp(s)).toLocaleTimeString('en-GB', {hour12: false})
}

function Plot({samples, metric, selected}: {
  samples: Snapshot[]
  metric: 'cpu' | 'memory'
  selected: Snapshot
}) {
  const Icon = metric === 'cpu' ? Cpu : MemoryStick
  const reading = selected[metric]
  const points = segments(samples, metric)
  const x = xPosition(selected, timestamp(samples[samples.length - 1]))
  const values = samples.flatMap(s => s[metric].value ?? [])
  return <section className={'metric ' + metric}>
    <div className="label">
      <h3><Icon size={18}/>{metric === 'cpu' ? 'CPU' : 'Memory'}</h3>
      <strong className={reading.value === null ? 'missing' : ''}>{display(reading)}</strong>
      <span>{metric === 'cpu' ? 'Total utilization' : display(selected.used) + ' used'}</span>
      <small>Peak <b>{values.length ? Math.max(...values).toFixed(1) + '%' : '—'}</b></small>
    </div>
    <div className="plot" aria-hidden="true">
      <div className="scale"><span>100%</span><span>50%</span><span>0%</span></div>
      <svg viewBox="0 0 1000 100" preserveAspectRatio="none">
        {Array.from({length: 7}, (_, i) => <line key={i} x1={i*1000/6} x2={i*1000/6} y2="100"/>)}
        {[0,25,50,75,100].map(y => <line key={y} y1={y} y2={y} x2="1000" />)}
        {points.map((line, i) => <g key={i}>
          <polygon points={line[0].split(',')[0] + ',100 ' + line.join(' ') + ' ' + line[line.length-1].split(',')[0] + ',100'} />
          <polyline points={line.join(' ')} />
        </g>)}
        <line className="cursor" x1={x} x2={x} y2="100" />
      </svg>
      {reading.value !== null && <i style={{left:x/10+'%', top:100-reading.value+'%'}}/>}
    </div>
  </section>
}

export function Activity({samples, paused}: {samples: Snapshot[]; paused: boolean}) {
  const [selection, select] = useState<string>()
  const latest = samples[samples.length - 1]
  const selected = samples.find(s => identity(s) === selection) ?? latest
  const index = samples.indexOf(selected)
  const step = (by: number) => select(identity(samples[Math.max(0, Math.min(samples.length - 1, index + by))]))
  return <>
    <div className="panel">
      <div className="section-title">
        <h2>Resource activity</h2>
        {selected !== latest && <button onClick={() => select(undefined)}>Return to latest</button>}
        <span>Last 60 seconds</span>
      </div>
      <div className="graphs" tabIndex={0} role="slider" aria-label="Inspect readings"
        aria-valuemin={0} aria-valuemax={samples.length - 1} aria-valuenow={index}
        aria-valuetext={clock(selected) + ', CPU ' + display(selected.cpu) + ', memory ' + display(selected.memory)}
        onKeyDown={e => {
          if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') step(-1)
          else if (e.key === 'ArrowRight' || e.key === 'ArrowUp') step(1)
          else if (e.key === 'Home') select(identity(samples[0]))
          else if (e.key === 'Escape' || e.key === 'End') select(undefined)
          else return
          e.preventDefault()
        }}
        onPointerDown={e => {
          const rect = e.currentTarget.querySelector('.plot')!.getBoundingClientRect()
          if (e.clientX < rect.left || e.clientX > rect.right) return
          const target = timestamp(latest) - 60000 * (1 - (e.clientX - rect.left) / rect.width)
          const nearest = samples.reduce((a,b) => Math.abs(timestamp(a)-target) < Math.abs(timestamp(b)-target) ? a : b)
          select(nearest === latest ? undefined : identity(nearest))
        }}>
        <Plot metric="cpu" samples={samples} selected={selected}/>
        <Plot metric="memory" samples={samples} selected={selected}/>
        <div className="axis" aria-hidden="true">{['60s','50s','40s','30s','20s','10s',paused ? 'Last' : '0s'].map(t => <span key={t}>{t}</span>)}</div>
      </div>
      <div className="inspect">
        <button aria-label="Earlier sample" disabled={!index} onClick={() => step(-1)}><ArrowLeft/></button>
        <time>{clock(selected)}</time>
        <button aria-label="Later sample" disabled={selected === latest} onClick={() => step(1)}><ArrowRight/></button>
        <span>{selected === latest ? 'Latest sample' : 'Selected sample'}</span>
      </div>
    </div>
    <section className="breakdown">
      <h2>Physical memory</h2>
      <div className="bar">{selected.memory.value !== null && <div style={{width:selected.memory.value+'%'}}/>}</div>
      <div className="quantities">
        <span>In use <b>{display(selected.used,2)}</b></span>
        <span>Available <b>{display(selected.available,2)}</b></span>
        <span>Total <b>{display(selected.total,2)}</b></span>
      </div>
    </section>
    {selected.activity && <section className="breakdown io">
      <div className="section-title"><h2>Disk and network</h2><span>{clock(selected)}</span></div>
      <div className="quantities">
        <h3><HardDrive/>Disk</h3>
        <span>Read <b>{display(selected.activity.disk_read)}</b></span>
        <span>Write <b>{display(selected.activity.disk_write)}</b></span>
      </div>
      <div className="quantities">
        <h3><Network/>Network</h3>
        <span>Received <b>{display(selected.activity.received)}</b></span>
        <span>Sent <b>{display(selected.activity.sent)}</b></span>
      </div>
      <div className="section-title"><h2>Fixed volumes</h2><span>Checked {new Date(selected.activity.volumes_observed_at).toLocaleTimeString('en-GB')}</span></div>
      {selected.activity.volumes.value?.length ? selected.activity.volumes.value.map(v =>
        <div className="quantities" key={v.drive}><h3>{v.drive}:</h3>
          <span>Free <b>{display(v.free)}</b></span><span>Total <b>{display(v.total)}</b></span>
        </div>) : <p>Fixed volume data unavailable.</p>}
    </section>}
  </>
}
