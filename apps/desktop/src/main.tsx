import { createRoot } from 'react-dom/client'
import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Activity as Pulse, Clock3, LayoutDashboard, Settings, Pause, Play, ShieldCheck } from 'lucide-react'
import { Activity, clock } from './Activity'
import { append, timestamp, type Snapshot, type Frame } from './telemetry'
import mark from '../mark.svg'
import './style.css'
import './processes.css'
import { List, TriangleAlert, History } from 'lucide-react'
import { RecordingControls, type Recording } from './Recording'
import { TimeMachine } from './TimeMachine'
import './history.css'
import { Incidents, type Incident } from './Incidents'
import { Processes, type ProcessRow } from './Processes'

function App() {
  const [samples, setSamples] = useState<Snapshot[]>([])
  const [page, navigate] = useState('Overview')
  const [recording, setRecording] = useState<Recording>()
  const [dismissed, dismiss] = useState(false)
  const [rows, setRows] = useState<ProcessRow[] | null>(null)
  const [processError, setProcessError] = useState(false)
  const [events, setEvents] = useState<Incident[]>([])
  const [theme, setTheme] = useState(localStorage.getItem('theme') ?? 'system')
  const [paused, setPaused] = useState(false)
  const [busy, setBusy] = useState(false)
  const [failed, setFailed] = useState(false)
  const [stale, setStale] = useState(false)
  const [actionError, setActionError] = useState(false)

  useEffect(() => {
    document.documentElement.dataset.theme = theme
    localStorage.setItem('theme', theme)
  }, [theme])

  useEffect(() => {
    let stopped = false
    let timer: number
    const refresh = async () => {
      try {
        const {paused, latest, rows, process_error, incidents, recording} = await invoke<Frame & {
          recording: Recording
          incidents: Incident[]
          rows: ProcessRow[] | null; process_error: boolean
        }>('get_snapshot', {includeProcesses: page === 'Processes'})
        if (stopped) return
        setRecording(recording)
        setEvents(incidents)
        setRows(rows)
        setProcessError(process_error)
        setFailed(false)
        setPaused(paused)
        setStale(!paused && !!latest && Date.now() - timestamp(latest) > 2000)
        if (latest) setSamples(previous => append(previous, latest))
      } catch {
        if (!stopped) setFailed(true)
      } finally {
        if (!stopped) timer = window.setTimeout(refresh, 500)
      }
    }
    refresh()
    return () => { stopped = true; clearTimeout(timer) }
  }, [page])

  useEffect(() => {
    const shortcut = (e: KeyboardEvent) => {
      if (!e.ctrlKey) return
      if (e.key === '1') navigate('Overview')
      else if (e.key === '2') navigate('Processes')
      else if (e.key === '3') navigate('Time Machine')
      else if (e.key === '4') navigate('Incidents')
      else if (e.key === ',') navigate('Settings')
      else return
      e.preventDefault()
    }
    window.addEventListener('keydown', shortcut)
    return () => window.removeEventListener('keydown', shortcut)
  }, [])

  async function toggle() {
    setBusy(true)
    try {
      await invoke('set_paused', {paused: !paused})
      setPaused(!paused)
      setActionError(false)
    } catch { setActionError(true) }
    finally { setBusy(false) }
  }

  const last = samples.at(-1)
  const state = failed ? 'Disconnected' : paused ? 'Paused' : stale ? 'Stale' :
    recording?.failed ? 'Recording unavailable' : recording?.status.options.recording ? 'Recording' : last ? 'Live only' : 'Starting'
  const offset = -new Date(last ? timestamp(last) : Date.now()).getTimezoneOffset()
  const zone = 'UTC' + (offset < 0 ? '−' : '+') + String(Math.floor(Math.abs(offset)/60)).padStart(2,'0') + ':' + String(Math.abs(offset)%60).padStart(2,'0')
  return <div className="app">
    <aside>
      <div className="brand"><img src={mark} alt=""/><span>Sentinel</span></div>
      <nav>
        <button aria-label="Overview" aria-current={page === 'Overview' ? 'page' : undefined} onClick={() => navigate('Overview')}><LayoutDashboard/><span>Overview</span></button>
        <button aria-label="Processes" aria-current={page === 'Processes' ? 'page' : undefined} onClick={() => navigate('Processes')}><List/><span>Processes</span></button>
        <button aria-label="Time Machine" aria-current={page === 'Time Machine' ? 'page' : undefined} onClick={() => navigate('Time Machine')}><History/><span>Time Machine</span></button>
        <button aria-label="Incidents" aria-current={page === 'Incidents' ? 'page' : undefined} onClick={() => navigate('Incidents')}><TriangleAlert/><span>Incidents</span></button>
        <button aria-label="Settings" aria-current={page === 'Settings' ? 'page' : undefined} onClick={() => navigate('Settings')}><Settings/><span>Settings</span></button>
      </nav>
      <div className="privacy"><ShieldCheck/><span>Local monitoring</span></div>
    </aside>
    <main>
      <header>
        <h1>{page}</h1>
        <span role="status" className={state === 'Live only' || state === 'Recording' ? 'live' : ''}><Pulse/>{state}</span>
        <button onClick={toggle} disabled={busy || failed || !last}>{paused ? <Play/> : <Pause/>}{paused ? 'Resume' : 'Pause'}</button>
      </header>
      <div className="workspace">
        {actionError && <p role="alert">Couldn’t change sampling. Try again.</p>}
        {recording?.failed && <p role="alert">Recording unavailable. Recent changes may not have been saved. Check storage and save your preferences again before restarting.</p>}
        {recording?.ready && !recording.configured && !recording.failed && !dismissed && page==='Overview' && <div className="setup">
          <RecordingControls state={recording}/>
          <button onClick={() => dismiss(true)}>Continue live only for now</button>
        </div>}
        {page === 'Settings' ? <>
          {recording?.ready && <RecordingControls key={recording.revision} state={recording}/>}
          <section className="settings">
          <h2>Appearance</h2>
          <label>Theme <select value={theme} onChange={e => setTheme(e.target.value)}>
            <option value="system">System</option><option value="dark">Dark</option><option value="light">Light</option>
          </select></label>
          <h2>Collection</h2>
          <p>Sentinel samples CPU and physical memory once per second. Pause stops new samples. Closing the window ends monitoring.</p>
          <p>Overview retains a minute in memory. Processes reads live names and IDs. Recording samples process usage for historical attribution. Names are saved only with separate consent.</p>
          <h2>Keyboard shortcuts</h2>
          <p>Ctrl+1 opens Overview. Ctrl+, opens Settings. Focus the graphs and use the arrow keys to inspect readings. Escape returns to the latest sample.</p>
        </section></> : failed ? <p role="alert">Can’t reach the Windows collector. Open Sentinel in the desktop app. Retrying automatically.</p>
          : page === 'Time Machine' ? recording?.ready ? <TimeMachine key={recording.revision} recording={recording} navigate={navigate}/> : <p>Opening history…</p>
          : stale ? <p role="alert">Samples are out of date. Waiting for the collector.</p>
          : page === 'Incidents' ? <Incidents entries={events}/>
          : page === 'Processes' ? <Processes rows={rows} paused={paused} error={processError}/>
          : last ? <Activity samples={samples} paused={paused}/> : <p>Reading system counters…</p>}
      </div>
      <footer><Clock3/>{last ? 'Last sample ' + clock(last) + ' ' + zone : 'Waiting for sample'}<span>1 s interval</span></footer>
    </main>
  </div>
}

createRoot(document.getElementById('root')!).render(<App/>)
