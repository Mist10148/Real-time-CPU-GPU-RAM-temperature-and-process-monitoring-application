import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

type Options = { recording: boolean; names: boolean; budget: number }
export type Recording = {
  ready: boolean
  configured: boolean
  revision: number
  failed: boolean
  status: { options: Options; committed_ms: number | null; oldest_ms: number | null; bytes: number }
}

export const date = (ms: number | null) => ms === null ? 'None' : new Date(ms).toLocaleString()
type Action = 'save' | 'forget' | 'clear'

export function RecordingControls({state}: {state: Recording}) {
  const { options, bytes, oldest_ms, committed_ms } = state.status
  const [draft, edit] = useState(options)
  const [working, setWorking] = useState(false)
  const [confirm, ask] = useState<Action>()
  const [message, notify] = useState('')

  async function save(action: Action) {
    const next = action === 'clear' ? {...options, recording:false, names:false}
      : action === 'forget' ? {...options, names:false} : draft
    setWorking(true)
    notify('')
    try {
      await invoke('change_history', { options: next, action })
      edit(next)
      notify(action === 'clear' ? 'History cleared. Recording is off.' :
        action === 'forget' ? 'Saved names removed.' : 'Recording preferences saved.')
    } catch {
      notify('Could not confirm the change. Check storage and try again.')
    } finally {
      setWorking(false)
      ask(undefined)
    }
  }

  return <section className="settings recording">
    <h2>{state.configured ? 'History and privacy' : 'Choose how Sentinel monitors this PC'}</h2>
    <p>Live only keeps measurements in memory until you quit. Recording lets you revisit the last seven days, subject to storage limits. Closing the window ends monitoring.</p>
    <fieldset disabled={working}>
      <legend>Monitoring mode</legend>
      <label><input type="radio" name="mode" checked={!draft.recording}
        onChange={() => edit({...draft, recording:false, names:false})}/>Live only</label>
      <label><input type="radio" name="mode" checked={draft.recording}
        onChange={() => edit({...draft, recording:true})}/>Record history on this PC</label>
      {draft.recording && <>
        <label><input type="checkbox" checked={draft.names}
          onChange={e => edit({...draft,names:e.target.checked})}/>Save executable names</label>
        <p>Without names, a contributor appears as “Process 4a5f”. Saving names can reveal app use, for example “rustc.exe”.</p>
        <label>History budget
          <select value={draft.budget} onChange={e => edit({...draft,budget:Number(e.target.value)})}>
            {[128,256,512].map(n => <option key={n} value={n}>{n} MiB</option>)}
          </select>
        </label>
        {draft.budget < options.budget && <p role="alert">Oldest data may expire sooner. Current use is {(bytes/1048576).toFixed(1)} MiB. Cleanup starts at {(draft.budget*.85).toFixed(1)} MiB.</p>}
      </>}
      <p>Stored in <code>%LOCALAPPDATA%\Sentinel</code> under your Windows account. Stopping recording keeps previous history.</p>
      {!confirm && <div className="actions">
        <button className="primary" onClick={() => save('save')}>{working ? 'Saving…' : 'Save preferences'}</button>
        {state.configured && <>
          <button onClick={() => ask('forget')}>Remove saved names</button>
          <button onClick={() => ask('clear')}>Clear history</button>
        </>}
      </div>}
      {confirm && <div role="group">
        <p>{confirm === 'clear' ? 'Delete recorded samples and incidents, and turn off recording?' :
          'Remove executable names from every recorded interval and turn off saving names?'} External reports and backups remain unchanged.</p>
        <div className="actions">
          <button onClick={() => ask(undefined)}>Cancel</button>
          <button onClick={() => save(confirm)}>Confirm removal</button>
        </div>
      </div>}
    </fieldset>
    <span role="status">{message}</span>
    {state.configured && <dl>
      <dt>Storage</dt><dd>{(bytes/1048576).toFixed(2)} / {options.budget} MiB</dd>
      <dt>Oldest retained</dt><dd>{date(oldest_ms)}</dd>
      <dt>Last commit</dt><dd>{date(committed_ms)}</dd>
    </dl>}
  </section>
}
