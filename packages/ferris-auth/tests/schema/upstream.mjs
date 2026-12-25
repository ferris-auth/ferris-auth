// Run from this directory with the locked reference node_modules.
import {capture} from './ddl.mjs'
import assert from 'node:assert/strict'
import {createRequire} from 'node:module'
import {readFileSync,writeFileSync} from 'node:fs'
import {resolve} from 'node:path'
import {DatabaseSync} from 'node:sqlite'
const base=resolve(process.argv[2])
const req=createRequire(resolve(base,'probe.cjs'))
const load=name=>import(req.resolve(name))
for(const name of ['better-auth','@better-auth/api-key','@better-auth/passkey'])
  assert.equal(JSON.parse(readFileSync(resolve(base,name,'package.json'))).version,'1.7.32')
globalThis.fetch=()=>{throw Error('offline')}
const {getAuthTables}=await load('better-auth/db')
const {getMigrations}=await load('better-auth/db/migration')
const {username,admin,organization,twoFactor,lastLoginMethod}=await load('better-auth/plugins')
const {passkey}=await load('@better-auth/passkey')
const {apiKey}=await load('@better-auth/api-key')
const keys=apiKey(['user','organization'].map(references=>({configId:references,references})))
const org=enabled=>organization({teams:{enabled}})
const steps=[['core',null],['username',username()],['admin',admin()],
  ['organization',org(false)],['teams',org(true)],['two-factor',twoFactor()],
  ['passkey',passkey()],['api-key',keys],['last-login-method',lastLoginMethod()]]
const all=new Map(),plugins=[]
for(const [owner,plugin] of steps){
  if(owner==='teams')plugins.pop()
  if(plugin)plugins.push(plugin)
  const database=new DatabaseSync(':memory:')
  const opts={database,plugins,telemetry:{enabled:false},logger:{disabled:true},rateLimit:{enabled:false}}
  await (await getMigrations(opts)).runMigrations()
  let n=0,before=all.size
  for(const [table,{fields}] of Object.entries(getAuthTables(opts))){
    const fk=database.prepare('select * from pragma_foreign_key_list(?)').all(table)
    const cols=database.prepare('select * from pragma_table_xinfo(?)').all(table)
    assert.equal(cols.length,Object.keys(fields).length+1)
    for(const c of cols){
      n++
      const f=fields[c.name]??(c.pk?{type:'string',required:true}:null)
      const key=table+'.'+c.name
      assert.equal(Boolean(c.notnull),f.required,key)
      const def=typeof f.defaultValue==='function'?'now':f.defaultValue??'-'
      const ref=fk.find(x=>x.from===c.name)
      assert.equal(ref?.table,f.references?.model,key)
      const target=ref?[ref.table,ref.to,ref.on_delete].join('.'):'-'
      const kind=c.pk?'pk':f.unique?'unique':'-'
      const row=[key,f.type+(f.required?'!':'?'),def,kind,target].join(' ')
      if(all.has(key))assert.equal(all.get(key).row,row)
      else all.set(key,{owner,row})
    }
  }
  assert.equal(n,all.size)
  assert.equal(all.size===before,owner==='last-login-method')
  if(owner==='last-login-method')capture(database)
  database.close()
}
assert.equal(all.size,115)
// Match the checked-in contract rows independently of the host locale.
const compareRows=(left,right)=>{
  if(left===right)return 0
  return left<right?-1:1
}
for(const group of ['core','plugins']){
 const text=[...all.values()].filter(({owner})=>(owner==='core')===(group==='core'))
   .map(({owner,row})=>owner+' '+row).sort(compareRows).join('\n')+'\n'
 const file=new URL(group+'.txt',import.meta.url)
 if(process.argv[3]==='--write')writeFileSync(file,text)
 else assert.equal(readFileSync(file,'utf8'),text)
}
console.log('Better Auth 1.7.32 native contract verified')
