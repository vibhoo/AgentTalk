const {invoke} = window.__TAURI__.core
const el = id => document.getElementById(id)
const names = {claude:'Claude', gemini:'Gemini'}
for (const [id, buddy] of Object.entries(window.team)) {
  const label = buddy.name + ' · ' + buddy.role
  el(id).querySelector('.person').textContent = buddy.name
  el(id).querySelector('.role').textContent = buddy.role
  names[id] = label + ' Codex'
}
const agents = [...Object.keys(window.team),'claude','gemini']
const online = new Set()
let selected = 'alex'

function select(agent) {
  selected = agent
  for (const id of agents) el(id).setAttribute('aria-current', id === agent)
  el('open').textContent = online.has(agent) ? 'Chat' : 'Connect'
}
function display(agent, state) {
  const status = el(agent + '-status')
  status.dataset.state = state
  status.textContent = state === 'Offline' ? 'Connect…' : state
  if (state === 'Offline') online.delete(agent)
  else online.add(agent)
  select(selected)
}
window.onstorage = event => {
  for (const id of agents) {
    if (event.key === id + '-status') display(id, event.newValue)
  }
}
function teamStatus(ok) {
  for (const id of Object.keys(window.team)) display(id, ok ? 'Available' : 'Offline')
}
invoke('connected').then(teamStatus).catch(() => teamStatus(false))
display('claude','Offline')
display('gemini','Offline')

async function openChat(agent) {
  if (!agent) return
  if (!online.has(agent)) {
    if (el('connection').open) return
    el('provider').textContent = 'Connect ' + (window.team[agent] ? 'Codex' : names[agent])
    el('secret').hidden = el('getkey').hidden = !!window.team[agent]
    el('details').textContent = !!window.team[agent] ? 'Continue in your browser using the Codex CLI.' :
      'Use a key from ' + (agent === 'claude' ? 'Anthropic Console' : 'Google AI Studio') +
      '. Chat only. API charges may apply. The key stays in memory until you quit.'
    el('problem').textContent = ''
    el('connection').showModal()
    return
  }
  try {
    await invoke('open_chat', {agent})
  } catch (error) { el('error').textContent = String(error) }
}
el('getkey').onclick = () => invoke('key_page',{agent:selected}).catch(error => {
  el('problem').textContent = String(error)
})
el('credentials').onsubmit = async event => {
  event.preventDefault()
  const agent = selected
  const key = el('key').value.trim()
  el('key').value = ''
  el('confirm').disabled = true
  el('problem').textContent = 'Connecting…'
  try {
    if (!!window.team[agent]) {
      await invoke('login')
      teamStatus(true)
      localStorage.setItem('codex-login', Date.now())
    }
    else await invoke('connect', {agent,key})
    display(agent, 'Available')
    if (el('connection').open && selected === agent) {
      el('connection').close()
      await openChat(agent)
    }
  } catch (error) { el('problem').textContent = String(error) }
  finally { el('confirm').disabled = false }
}
el('back').onclick = () => el('connection').close()
el('connection').onclose = () => { el('key').value = '' }
for (const agent of agents) {
  const row = el(agent)
  row.onclick = event => {
    select(agent)
    if (event.detail === 0 || !online.has(agent)) return openChat(agent)
    row.focus()
  }
  row.ondblclick = () => openChat(agent)
}
const search = el('search')
search.oninput = () => {
  for (const agent of agents) el(agent).hidden = !names[agent].toLowerCase().includes(search.value.trim().toLowerCase())
  el('teamTitle').hidden = Object.keys(window.team).every(id => el(id).hidden)
  el('providers').hidden = el('claude').hidden && el('gemini').hidden
  select(agents.find(agent => !el(agent).hidden))
  el('empty').hidden = !!selected
  el('open').disabled = !selected
}
search.onkeydown = event => {
  if (event.key === 'Enter') return openChat(selected)
  if (!selected || !['ArrowUp','ArrowDown'].includes(event.key)) return
  event.preventDefault()
  const visible = agents.filter(id => !el(id).hidden)
  const next = visible.indexOf(selected) + (event.key === 'ArrowDown' ? 1 : -1)
  select(visible[(next + visible.length) % visible.length])
  el(selected).scrollIntoView({block:'nearest'})
}
el('open').onclick = () => openChat(selected)
el('view').onclick = () => {
  const compact = document.body.classList.toggle('compact')
  el('view').setAttribute('aria-pressed', compact)
  el('view').textContent = compact ? 'Full view' : 'Compact view'
}
el('help').onclick = () => el('instructions').showModal()
function profile() {
  el('name').textContent = localStorage.displayName || 'Me'
  el('mood').textContent = localStorage.mood || 'Available'
}
profile()
el('settings').onclick = el('mood').onclick = () => {
  el('username').value = el('name').textContent
  el('message').value = localStorage.mood || ''
  el('preferences').showModal()
}
el('cancel').onclick = () => el('preferences').close()
el('preferences').onsubmit = () => {
  localStorage.displayName = el('username').value.trim()
  localStorage.mood = el('message').value.trim()
  profile()
}
