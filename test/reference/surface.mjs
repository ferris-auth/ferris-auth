import assert from 'node:assert/strict'
import {registration} from "./registration.mjs"
import { readFileSync,writeFileSync } from 'node:fs'
import { enabled,versions,auth } from './library.mjs'
const names=['username','phoneNumber','admin','organization','twoFactor','passkey',
  'apiKey','jwt','mcp','lastLoginMethod']
const packages=Object.keys(versions).map(name=>{
  const {repository,version}=JSON.parse(readFileSync('node_modules/'+name+'/package.json'))
  assert.equal(version,'1.7.32')
  assert.equal(repository.url,'git+https://github.com/better-auth/better-auth.git')
  assert.equal(repository.directory,'packages/'+name.split('/').at(-1))
  return {name,version,repository}
})
const routes=endpoints=>Object.entries(endpoints??{}).map(([name,e])=>({
  name,method:e.options?.method??null,path:e.path??null,serverOnly:!e.path
}))
const schema=plugin=>Object.fromEntries(Object.entries(plugin.schema??{})
  .map(([k,v])=>[k,Object.keys(v.fields??{})]))
const plugins=enabled.map((p,i)=>({
  id:p.id,factory:names[i],version:p.version,
  source:({passkey:'@better-auth/passkey',apiKey:'@better-auth/api-key',
    mcp:'@better-auth/mcp'})[names[i]]??'better-auth/plugins',
  teams:p.id==='organization'?p.options.teams.enabled:undefined,
  schema:schema(p),init:!!p.init,onRequest:!!p.onRequest,
  before:p.hooks?.before?.length??0,after:p.hooks?.after?.length??0,
  rateLimits:p.rateLimit?.length??0,errors:Object.keys(p.$ERROR_CODES??{}),
  endpoints:routes(p.endpoints)
}))
assert.deepEqual(plugins.map(p=>p.id),['username','phone-number','admin','organization',
  'two-factor','passkey','api-key','jwt','oauth-provider','last-login-method'])
const api=routes(auth.api)
writeFileSync('surface.json',JSON.stringify({packages,plugins,api,registration:await registration()},null,2)+'\n')
console.log('Factories',plugins.length,'API entries',api.length)
