const assert = require('node:assert/strict')
const test = require('node:test')
const fs = require('node:fs')

test('only contacts appear at launch, double click or keyboard opens chat', async () => {
  const [main, chat] = require('../src-tauri/tauri.conf.json').app.windows
  assert.ok(main.width < main.height && chat.width > chat.height)
  assert.equal(chat.visible, false)
  assert.doesNotMatch(fs.readFileSync('ui/index.html','utf8'), /textarea/)
  const contact = {focus(){}}, status = {dataset:{}}, calls = []
  const search = {}, empty = {}
  const elements = {alex:contact, key:{}, search, empty, connection:{showModal(){this.open=true},close(){this.open=false}}}
  for (const id of ['alex','maya','sam','claude','gemini']) {
    elements[id] ??= {}
    elements[id].scrollIntoView = () => {}
    elements[id].querySelector = () => ({})
    elements[id].setAttribute = () => {}
    elements[id+'-status'] = {dataset:{}}
  }
  global.document = {getElementById: id => elements[id] ??= {}}
  global.localStorage = {}
  global.window = {__TAURI__: {core: {invoke: async (command,args) => {calls.push(command); if(command==='open_chat')calls.push(args.agent);return true}}}}
  require('../ui/team.js')
  require('../ui/contacts.js')
  await Promise.resolve()
  search.value = 'unknown'
  search.oninput()
  assert.equal(contact.hidden, true)
  search.value = 'CoD'
  search.oninput()
  assert.equal(contact.hidden, false)
  contact.onclick({detail:1})
  assert.ok(!calls.includes('open_chat'))
  await contact.ondblclick()
  await contact.onclick({detail:0})
  assert.equal(calls.filter(c => c === 'open_chat').length,2)
  assert.ok(calls.includes('alex'))
  for (const [id, role] of [['alex','Developer'],['maya','Designer'],['sam','Reviewer']]) {
    assert.equal(elements[id+'-status'].dataset.state,'Available')
    search.value = role
    search.oninput()
    await elements.open.onclick()
    assert.equal(calls.at(-1), id)
    assert.ok(require('../src-tauri/tauri.conf.json').app.windows.some(w => w.label === id && !w.visible))
  }
  window.onstorage({key:'maya-status',newValue:'New reply'})
  assert.equal(elements['maya-status'].textContent,'New reply')
  assert.equal(elements['sam-status'].dataset.state,'Available')
  search.value = ''
  search.oninput()
  search.onkeydown({key:'ArrowDown',preventDefault(){}})
  await elements.open.onclick()
  assert.equal(calls.at(-1),'maya')
  search.value = 'gem'
  search.oninput()
  await elements.gemini.onclick({detail:1})
  assert.equal(elements.connection.open,true)
  assert.ok(!calls.includes('gemini'))
  elements.key.value='demo'
  await elements.credentials.onsubmit({preventDefault(){}})
  assert.equal(elements.key.value,'')
  assert.equal(calls.at(-1),'gemini')
  assert.equal(elements['claude-status'].dataset.state,'Offline')
})
