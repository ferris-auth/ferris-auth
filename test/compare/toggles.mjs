import {setup} from './od-config.mjs'
import {origin} from '../reference/plugins.mjs'
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const routes={
 username:'POST /sign-in/username',admin:'GET /admin/list-users',
 organization:'GET /organization/list',teams:'GET /organization/list-teams',
 'api-key':'GET /api-key/list','two-factor':'POST /two-factor/enable',
 passkey:'GET /passkey/generate-register-options'
}
const sql="SELECT t.name||'.'||p.name AS field FROM sqlite_schema t,pragma_table_info(t.name) p WHERE t.type='table' ORDER BY 1"
async function probe(omit){
 const {auth,db,list}=await setup(omit)
 const fields=db.prepare(sql).all().map(r=>r.field)
 const statuses={}
 for(const [key,route] of Object.entries(routes)){
   const [method,path]=route.split(' ')
   const r=await auth.handler(new Request(origin+'/api/auth'+path,{
     method,headers:{origin,'content-type':'application/json'},body:method==='POST'?'{}':undefined}))
   statuses[key]=r.status
 }
 db.close()
 return {fields,statuses,ids:list.map(p=>p.id)}
}
const full=await probe('')
const rust=JSON.parse(readFileSync(0,'utf8'))
assert.deepEqual(rust.registry,full.ids)
console.log('Registry order',rust.registry.join(','),'unsupported',rust.unsupported.join(','))
const missing=full.fields.filter(f=>!rust.fields.includes(f))
const extra=rust.fields.filter(f=>!full.fields.includes(f))
console.log('Migrated fields JS',full.fields.length,'Rust',rust.fields.length,
 'missing',JSON.stringify(missing),'extra',JSON.stringify(extra))
let gaps=missing.length+extra.length
for(const [key,route] of Object.entries(routes)){
 const off=await probe(key)
 const onCode=full.statuses[key],offCode=off.statuses[key]
 assert.notEqual(onCode,404,key)
 assert.equal(offCode,404,key)
 const removed=full.fields.filter(f=>!off.fields.includes(f))
 const actual=rust.statuses[route]
 console.log(key, 'JS on/off',onCode,offCode,'fields removed',removed.length,
  'Rust default',actual,'Rust off missing')
 gaps+=Number(actual!==onCode)
}
console.log('Rust toggle wiring',rust.runtimeToggles?'requires paired evidence':'missing')
const missingPairs=Object.keys(routes).length
process.exitCode=Number(gaps+missingPairs>0)
