// Run with Node 26 from a pinned fixture install. No network or server.
import {DatabaseSync} from 'node:sqlite'
import {readFileSync} from 'node:fs'
import {createRequire} from 'node:module'
import {resolve} from 'node:path'
import assert from 'node:assert/strict'
globalThis.fetch=async()=>{throw Error('offline')}
const req=createRequire(resolve(process.argv[2]??'test/reference/node_modules','probe.cjs'))
const load=n=>import(req.resolve(n))
const {getMigrations}=await load('better-auth/db/migration')
const {jwt,username,organization,admin,twoFactor,lastLoginMethod}=await load('better-auth/plugins')
const {mcp}=await load('@better-auth/mcp')
const {passkey}=await load('@better-auth/passkey')
const {apiKey}=await load('@better-auth/api-key')
const native=new DatabaseSync(':memory:')
const plugins=[username(),admin(),organization({teams:{enabled:true}}),twoFactor(),passkey(),
  apiKey(['user','organization'].map(references=>({configId:references,references}))),
  lastLoginMethod(),jwt(),mcp({resource:'https://issuer.example.test/mcp',
  loginPage:'/login',consentPage:'/consent'})]
for(const name of ['better-auth','@better-auth/mcp','@better-auth/oauth-provider']){
 const dir=resolve(process.argv[2]??'test/reference/node_modules',name)
 assert.equal(JSON.parse(readFileSync(resolve(dir,'package.json'))).version,'1.7.32')
}
await (await getMigrations({plugins,database:native,telemetry:{enabled:false},
  logger:{disabled:true},rateLimit:{enabled:false}})).runMigrations()
const rust=new DatabaseSync(':memory:')
const root=new URL('../../packages/better-auth/src/db/',import.meta.url)
for(const file of ['native/native-core','native/native-plugins','native/native-indexes',
 'protocol/jwt','protocol/clients','protocol/tokens','protocol/indexes']){
 rust.exec(readFileSync(new URL(file+'.sql',root),'utf8'))
}
const list=db=>db.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema WHERE type IN ('table','index') ORDER BY name").all()
assert.deepEqual(list(rust),list(native))
let fields=0,refs=0,indexes=0
for(const r of list(rust).filter(r=>r.type==='table')){
 const meta=(db,key)=>db.prepare('SELECT * FROM pragma_'+key+'(?)').all(r.name)
 for(const name of ['table_xinfo','foreign_key_list','index_list']){
   assert.deepEqual(meta(rust,name),meta(native,name))
 }
 fields+=meta(rust,'table_xinfo').length
 refs+=meta(rust,'foreign_key_list').length
 indexes+=meta(rust,'index_list').length
}
assert.deepEqual([fields,refs,indexes],[222,23,61])
console.log('Native OAuth profile matched 222 fields, 23 references and 61 indexes')
