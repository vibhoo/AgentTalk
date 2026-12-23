const assert = require('node:assert/strict')
const test = require('node:test')
const fs = require('node:fs')
const vm = require('node:vm')

async function chat(label, failAt) {
  const elements = {}, states = [], requests = []
  const node = () => ({dataset:{},style:{setProperty(){}},firstChild:{},form:{},value:'',
    focus(){},setAttribute(){},append(){},remove(){},replaceChildren(){}})
  const document = {body:{classList:{add(){}},style:{setProperty(){}}},hasFocus:()=>false,
    getElementById:id=>elements[id]??=node(),querySelector:node,createElement:node}
  const invoke = async (cmd,args) => {
    if (cmd==='connected') return true
    if (cmd==='folder') return '/demo'
    assert.equal(cmd,'send')
    requests.push(args)
    if (requests.length === failAt) throw Error('failed')
    const answer = 'answer '+requests.length
    args.events.onmessage(answer)
    return [label+'-session',answer]
  }
  const window = {__TAURI__:{core:{invoke,Channel:class{}},window:{getCurrentWindow:()=>({label})}}}
  const context = vm.createContext({window,document,localStorage:{setItem:(k,v)=>states.push([k,v])}})
  for(const file of ['team','app']) vm.runInContext(fs.readFileSync('ui/'+file+'.js','utf8'),context)
  await new Promise(resolve=>setImmediate(resolve))
  await elements.folder.onclick()
  const submit = async prompt => {
    elements.message.value=prompt
    elements.message.oninput()
    await elements.message.form.onsubmit({preventDefault(){}})
  }
  return {elements,states,requests,window,submit}
}

for (const label of ['alex','maya','sam']) test(label + ' uses Codex and flags background replies', async () => {
  const {elements,states,requests,window,submit} = await chat(label)
  for(const prompt of ['Look around','What next?']) {
    await submit(prompt)
    assert.equal(requests.at(-1).task,false)
    assert.ok(requests.at(-1).prompt.includes(window.team[label].instruction))
    assert.deepEqual(states.at(-1),[label+'-status','New reply'])
    window.onfocus()
    assert.equal(states.at(-1)[1],'Available')
  }
  assert.equal(requests[1].session,label+'-session')
  assert.ok(states.some(([,state])=>state==='Working…'))
})

test('only Alex can opt into a fresh Sam review and read-only follow-up', async () => {
  for (const id of ['maya','sam','alex']) {
    const {elements,requests,submit,window} = await chat(id)
    assert.equal(elements.reviewOption.hidden,true)
    elements.task.onclick()
    assert.equal(elements.reviewOption.hidden,id!=='alex')
    elements.review.checked=true
    await submit('fix the bug')
    if (id!=='alex') { assert.equal(requests.length,1); continue }
    assert.deepEqual(requests.map(r=>r.task),[true,false,false])
    assert.deepEqual(requests.map(r=>r.more),[true,true,false])
    assert.equal(requests[1].session,null)
    assert.ok(requests[1].prompt.includes(window.team.sam.instruction))
    assert.match(requests[1].prompt,/fix the bug/)
    assert.match(requests[1].prompt,/answer 1/)
    assert.equal(requests[2].session,'alex-session')
    assert.match(requests[2].prompt,/answer 2/)
    assert.equal(elements.review.checked,false)
    elements.task.onclick()
    await submit('another task')
    assert.equal(requests.length,4)
  }
})

for(const failAt of [1,2,3]) test('stop at failed turn '+failAt+' without repeating edits',async()=>{
  const {elements,requests,submit,states}=await chat('alex',failAt)
  elements.task.onclick()
  elements.review.checked=true
  await submit('edit')
  assert.equal(requests.length,failAt)
  assert.equal(elements.message.value,failAt===1?'edit':'')
  assert.equal(states.at(-1)[1],'Needs attention')
  if(failAt>1) {
    await submit('what happened?')
    assert.equal(requests.at(-1).task,false)
    assert.equal(requests.at(-1).session,'alex-session')
  }
})

test('changing mode preserves the end of a chat or the current reading position', async () => {
  const {elements} = await chat('alex')
  const log = elements.log
  Object.assign(log, {scrollTop:200, scrollHeight:400, clientHeight:200})
  elements.task.onclick()
  assert.equal(log.scrollTop,400)
  log.scrollTop = 50
  elements.chat.onclick()
  assert.equal(log.scrollTop,50)
})
