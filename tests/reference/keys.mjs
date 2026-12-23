import {agent,save,rows} from './record.mjs'
import {auth,ids,db} from './library.mjs'
import {credentials} from './sample.mjs'
import {clean} from './wire.mjs'
import assert from 'node:assert/strict'
const call=agent('sample')
await call('login','sign-in/username',credentials)
for(const configId of ['user','organization']){
  const scope=configId==='user'?{configId}:{configId,organizationId:ids.org}
  const list='api-key/list?'+new URLSearchParams(scope)
  const {raw,status}=await call(configId+'.create','api-key/create',{...scope,name:'fixture'})
  assert.equal(status,200)
  const {id:keyId,key}=raw
  assert.ok(db.prepare('select key from apikey where id=?').get(keyId).key!==key)
  await call(configId+'.list',list)
  async function verify(action,label,expected){
    const permissions={workspace:[action]}
    const result=await auth.api.verifyApiKey({body:{configId,key,permissions}})
    assert.equal(result.valid,expected)
    rows.push({id:configId+'.'+label,serverOnly:'verifyApiKey',configId,permissions,
      response:clean(result),state:{stored:!!db.prepare('select id from apikey where id=?').get(keyId)}})
  }
  await verify('read','allow',true)
  await verify('write','deny',false)
  await call(configId+'.delete','api-key/delete',{configId,keyId})
  await verify('read','revoked',false)
  await call(configId+'.gone',list)
  assert.ok(!JSON.stringify(rows).includes(key))
}
save('keys')
