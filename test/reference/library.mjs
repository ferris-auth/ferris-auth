import { DatabaseSync } from 'node:sqlite'
import { randomUUIDv7, randomBytes } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { betterAuth } from 'better-auth'
import { getMigrations } from 'better-auth/db/migration'
import { hashPassword } from 'better-auth/crypto'
import { plugins,origin } from './plugins.mjs'
import assert from 'node:assert/strict'

export const versions={}
for(const name of ['better-auth','@better-auth/core','@better-auth/api-key',
  '@better-auth/mcp','@better-auth/oauth-provider','@better-auth/passkey']){
  versions[name]=JSON.parse(readFileSync('node_modules/'+name+'/package.json')).version
  assert.equal(versions[name],'1.7.32')
}
globalThis.fetch=async()=>{throw Error('No network in reference')}
export const db=new DatabaseSync(':memory:')
export const messages=[]
export const enabled=plugins(async data=>{messages.push(data)})
export const options={
  baseURL:origin, trustedOrigins:[origin], database:db,
  secret:randomBytes(48).toString('base64url'),
  telemetry:{enabled:false},logger:{disabled:true},rateLimit:{enabled:false},
  emailAndPassword:{enabled:true,disableSignUp:true},
  session:{expiresIn:43200,disableSessionRefresh:true,cookieCache:{enabled:false}},
  advanced:{useSecureCookies:true,cookiePrefix:'fixture',database:{generateId:()=>randomUUIDv7()}},
  plugins:enabled
}
await (await getMigrations(options)).runMigrations()
export const auth=betterAuth(options)
await auth.$context
export const password=randomBytes(24).toString('hex')
export const phone='+12025550142'
export const ids={}
const digest=await hashPassword(password)
export const insert=(table,fields)=>{
  const columns=Object.keys(fields)
  db.prepare('insert into "'+table+'" ("'+columns.join('","')+'") values ('+
    columns.map(()=>'?').join(',')+')').run(...Object.values(fields))
}
const now=new Date().toISOString()
for(const [username,role] of Object.entries({alice:'user',bob:'user',chief:'superadmin',manager:'admin'})){
  const id=ids[username]=randomUUIDv7()
  insert('user',{id,name:username,email:username+'@example.invalid',emailVerified:1,
    username,displayUsername:username,role,createdAt:now,updatedAt:now,banned:0,twoFactorEnabled:0,
    phoneNumber:username==='bob'?phone:null,phoneNumberVerified:username==='bob'?1:0})
  insert('account',{id:randomUUIDv7(),userId:id,accountId:id,providerId:'credential',
    password:digest,createdAt:now,updatedAt:now})
}
export function company(){
  ids.org=randomUUIDv7()
  insert('organization',{id:ids.org,name:'Example',slug:'example',createdAt:now})
  for(const user of ['alice','bob']){
    insert('member',{id:randomUUIDv7(),userId:ids[user],organizationId:ids.org,
      role:user==='alice'?'owner':'member',createdAt:now})
  }
}
