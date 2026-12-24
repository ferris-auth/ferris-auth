import assert from 'node:assert/strict'
import {betterAuth} from 'better-auth'
import {apiKey} from '@better-auth/api-key'
import {db,options,ids,versions,password} from './library.mjs'

assert.equal(versions['@better-auth/api-key'],'1.7.32')
const plugin=apiKey({
  configId:'user',references:'user',
  permissions:{defaultPermissions:{workspace:['read']}}
})
const app=betterAuth({
  ...options,plugins:[plugin,...options.plugins.filter(p=>p.id==='username')]
})
const send=(path,data,cookie='')=>app.handler(new Request(options.baseURL+'/api/auth/'+path,{
  method:'POST',headers:{origin:options.baseURL,cookie,'content-type':'application/json'},
  body:JSON.stringify(data)
}))
async function signIn(username){
  const reply=await send('sign-in/username',{username,password})
  assert.equal(reply.status,200)
  return reply.headers.getSetCookie().map(c=>c.split(';')[0]).join('; ')
}
const owner=await signIn('alice'), outsider=await signIn('bob')
const key=await app.api.createApiKey({body:{
  configId:'user',userId:ids.alice,name:'Fixture',remaining:2
}})
const update=async(data,cookie=owner)=>{
  const response=await send('api-key/update',{configId:'user',keyId:key.id,...data},cookie)
  return [response.status,await response.json()]
}
const verify=()=>app.api.verifyApiKey({body:{
  configId:'user',key:key.key,permissions:{workspace:['read']}
}})
let [status,value]=await update({enabled:false})
assert.equal(status,200)
assert.equal(value.enabled,false)
assert.equal((await verify()).error.code,'KEY_DISABLED')
;[status,value]=await update({name:'Renamed'})
assert.equal(status,200)
assert.equal(value.name,'Renamed')
assert.equal(value.enabled,false)
assert.equal((await update({enabled:true},outsider))[0],404)
;[status,value]=await update({enabled:true})
assert.equal(status,200)
assert.equal(value.enabled,true)
assert.equal(value.name,'Renamed')
assert.equal(Object.hasOwn(value,'key'),false)
assert.equal((await update({enabled:true}))[0],200)
assert.equal((await verify()).key.remaining,1)
assert.equal(db.prepare('SELECT remaining FROM apikey WHERE id=?').get(key.id).remaining,1)
console.log('1.7.32 owner restore, disabled rename, foreign denial and subsequent debit passed')
