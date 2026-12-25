// Metadata only. The paired ceremony fixture verifies the actual public key.
import assert from 'node:assert/strict'
import {randomUUIDv7, randomBytes} from 'node:crypto'
import {client} from './wire.mjs'
import {db, ids, insert, password} from './library.mjs'

const owner = client(), guest = client()
const login = await owner({method:'POST',path:'/api/auth/sign-in/username',
  body:{username:'alice',password}})
assert.equal(login.result.status,200)
const id = randomUUIDv7()
insert('passkey',{id,userId:ids.alice,name:'Fixture',credentialID:randomBytes(24).toString('base64url'),
  publicKey:'inert',counter:0,deviceType:'singleDevice',backedUp:0,createdAt:new Date().toISOString()})
const list = 'list-user-passkeys', update = 'update-passkey', del = 'delete-passkey'
const absent = randomUUIDv7()
const rows = []
for (const [route,body,anonymous=false] of [
  [list,null,true], [list,null], [update,{id,name:'Named'},true],
  [update,{id:absent,name:'Named'}], [update,{id,name:' '}],
  [update,{}], [update,{id}], [update,{name:'ok'}], [update,{id,name:null}],
  [update,{id:4,name:''}], [update,{id,name:[]}], [update,{id,name:{}}],
  [update,{id,name:false}], [update,{id,name:'\ufeff'}], [update,[]],
  [update,{id:'',name:'label'}], [update,{},true], [update,{id,name:' '},true],
  [update,{id,name:'  hardware  '}], [update,{id,name:'\ufeff\u0085\ufeff'}], [update,{id,name:'Fixture'}], [list,null],
  [del,{id},true], [del,{},true], [del,{}], [del,{id:null}], [del,{id:''}],
  [del,{id:absent}], [del,{id}], [del,{id}], [list,null]
]) {
  const {result:{status,body:response}} = await (anonymous?guest:owner)({
    path:'/api/auth/passkey/'+route, method:body===null?'GET':'POST', body:body??undefined
  })
  if(body?.name==='\ufeff\u0085\ufeff') {
    assert.equal(status,200)
    assert.equal(response.passkey?.name,'\u0085')
  }
  const key = Array.isArray(response) ? response[0] : response.passkey
  if(key) {
    assert.equal(key.id,id)
    assert.equal(key.userId,ids.alice)
    assert.ok(Number.isFinite(Date.parse(key.createdAt)))
    delete key.id
    delete key.userId
    delete key.createdAt
  }
  if(body?.id===id) body.id = 'owner'
  const state = db.prepare('SELECT name FROM passkey').get()?.name??null
  rows.push({route,body,anonymous,status,response,state})
}
process.stdout.write(JSON.stringify(rows))
