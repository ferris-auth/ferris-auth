import {compareFields} from '../reference/order.mjs'
import {createRequire} from 'node:module'
import {readFileSync} from 'node:fs'
import {randomBytes} from 'node:crypto'
import assert from 'node:assert/strict'
import {plugins,origin} from '../reference/plugins.mjs'

const req=createRequire(new URL('../reference/plugins.mjs',import.meta.url))
const {betterAuth}=await import(req.resolve('better-auth'))
const {getAuthTables}=await import(req.resolve('better-auth/db'))
const {organization,lastLoginMethod}=await import(req.resolve('better-auth/plugins'))
const ref=JSON.parse(readFileSync(new URL('../reference/surface.json',import.meta.url)))
globalThis.fetch=async()=>{throw Error('offline')}
const manifest={}
async function probe(name,list){
  const options={plugins:list,baseURL:origin,secret:randomBytes(48).toString('hex'),
    telemetry:{enabled:false},logger:{disabled:true},database:new DatabaseSync(':memory:')}
  const auth=betterAuth(options)
  try {await auth.$context} catch(e){
    if(name!=='without-jwt'||e.message!=='jwt_config')throw e
    manifest[name]={error:e.message}
    options.database.close()
    return
  }
  const api=Object.entries(auth.api).map(([key,e])=>[key,e.options?.method??null,e.path??null])
  const columns=Object.entries(getAuthTables(options)).flatMap(([t,s])=>
    Object.keys(s.fields).map(k=>t+'.'+k)).sort(compareFields)
  manifest[name]={plugins:list.map(p=>p.id),api,columns}
  options.database.close()
}
import {DatabaseSync} from 'node:sqlite'
await probe('core',[])
await probe('configured',plugins())
for(const {id} of ref.plugins)
  await probe('without-'+id,plugins().filter(p=>p.id!==id))
await probe('organization', [organization({teams:{enabled:false}})])
await probe('teams',[organization({teams:{enabled:true}})])
await probe('cookie',[lastLoginMethod({storeInDatabase:false})])
await probe('stored',[lastLoginMethod({storeInDatabase:true})])
assert.deepEqual(manifest.configured.plugins,ref.plugins.map(p=>p.id))
assert.deepEqual(manifest.configured.api,ref.api.map(e=>[e.name,e.method,e.path]))
assert(!manifest.core.columns.includes('user.username'))
assert(manifest.configured.columns.includes('user.username'))
assert(!manifest.cookie.columns.includes('user.lastLoginMethod'))
assert(manifest.stored.columns.includes('user.lastLoginMethod'))
assert(manifest.teams.columns.includes('team.name'))
assert(!manifest.organization.columns.includes('team.name'))
console.log(JSON.stringify(manifest))
