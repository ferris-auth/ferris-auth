import assert from 'node:assert/strict'
import {test} from 'node:test'
import {auth, db, phone, password, messages} from './library.mjs'
import {credentials} from './sample.mjs'
import {client} from './wire.mjs'

test('preserve scoped sign-in, API-key usage, TOTP and empty-delete behavior',async()=>{
  const call=client()
  const post=(path,body,send=call)=>send({method:'POST',path:'/api/auth/'+path,body})
  for(const [name,body,send] of [
    ['username',credentials,call],
    ['phone-number',{phoneNumber:phone,password},client()]
  ]){
    const {result,cookies}=await post('sign-in/'+name,body,send)
    assert.equal(result.status,200)
    assert.ok(cookies.some(c=>c.hint===name))
  }
  assert.equal(messages.length,0)

  const configId='user'
  const created=await post('api-key/create',{configId,name:'fixture'})
  assert.equal(created.result.status,200)
  const {id,key}=created.raw
  db.prepare('UPDATE apikey SET remaining=3,rateLimitMax=1 WHERE id=?').run(id)
  const verify=()=>auth.api.verifyApiKey({body:{configId,key,permissions:{workspace:['read']}}})
  assert.equal((await verify()).valid,true)
  const counts=()=>db.prepare('SELECT remaining,requestCount FROM apikey WHERE id=?').get(id)
  const after=counts()
  assert.equal(after.remaining,2)
  assert.equal((await verify()).valid,false)
  assert.deepEqual(counts(),after)

  const proof={password:credentials.password}
  const setup=await post('two-factor/enable',proof)
  assert.equal(setup.result.status,200)
  const current=await post('two-factor/get-totp-uri',proof)
  assert.equal(current.result.status,200)
  assert.equal(new URL(current.raw.totpURI).searchParams.get('issuer'),'Fixture')

  const count=()=>db.prepare('SELECT count(*) AS n FROM user').get().n
  const before=count()
  assert.ok(before>0)
  const {adapter}=await auth.$context
  await adapter.delete({model:'user',where:[]})
  assert.equal(count(),before)
  console.log('1.7.32 native patch checks passed')
})
