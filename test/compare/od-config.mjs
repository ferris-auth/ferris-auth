import {DatabaseSync} from 'node:sqlite'
import {randomBytes,randomUUIDv7} from 'node:crypto'
import {createRequire} from 'node:module'
import {plugins,origin} from '../reference/plugins.mjs'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const req=createRequire(new URL('../reference/plugins.mjs',import.meta.url))
const load=name=>import(req.resolve(name))
const {betterAuth}=await load('better-auth')
const {getMigrations}=await load('better-auth/db/migration')
const {username,admin,organization,twoFactor,lastLoginMethod}=await load('better-auth/plugins')
const {passkey}=await load('@better-auth/passkey')
for(const name of ['better-auth','@better-auth/api-key','@better-auth/passkey']){
  const path=new URL('../reference/node_modules/'+name+'/package.json',import.meta.url)
  assert.equal(JSON.parse(readFileSync(path)).version,'1.7.32')
}
globalThis.fetch=async()=>{throw Error('offline')}
export async function setup(omit=''){
  const db=new DatabaseSync(':memory:')
  const keys=plugins().find(p=>p.id==='api-key')
  const list=[username({minUsernameLength:3,maxUsernameLength:32}),admin(),
    organization({teams:{enabled:omit!=='teams'},allowUserToCreateOrganization:false}),
    twoFactor(),passkey({rpID:new URL(origin).hostname,origin}),keys,lastLoginMethod()]
    .filter(p=>omit!=='core'&&p.id!==omit)
  const options={
    baseURL:origin, trustedOrigins:[origin], database:db,plugins:list,
    secret:randomBytes(48).toString('hex'),telemetry:{enabled:false},logger:{disabled:true},
    rateLimit:{enabled:false},emailAndPassword:{enabled:true,disableSignUp:true},
    session:{expiresIn:28800,disableSessionRefresh:true,cookieCache:{enabled:false}},
    advanced:{useSecureCookies:true,cookiePrefix:'fixture',database:{generateId:()=>randomUUIDv7()}},
  }
  if(list.some(p=>p.id==='organization')){
    options.databaseHooks={session:{create:{before:async s=>{
      const m=db.prepare('SELECT organizationId FROM member WHERE userId=? ORDER BY createdAt,id LIMIT 1').get(s.userId)
      if(!m)throw Error('membership required')
      return {data:{...s,activeOrganizationId:m.organizationId}}
    }}}}
  }
  await (await getMigrations(options)).runMigrations()
  const auth=betterAuth(options)
  await auth.$context
  return {auth,db,list}
}
