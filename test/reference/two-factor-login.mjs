import {compareFields} from './order.mjs'
import assert from 'node:assert/strict'
import {base32} from '@better-auth/utils/base32'
import {betterAuth} from 'better-auth'
import {twoFactor} from 'better-auth/plugins'
import {options,db,password,versions} from './library.mjs'

assert.equal(versions['better-auth'],'1.7.32')
let otp
const plugin=twoFactor({otpOptions:{sendOTP:data=>{otp=data.otp}}})
const auth=betterAuth({...options,plugins:options.plugins.map(p=>p.id==='two-factor'?plugin:p)})
const origin=options.baseURL
let jar=new Map()
const cookie=type=>[...jar.keys()].find(k=>k.endsWith('.'+type))
const rows=()=>db.prepare('SELECT count(*) n FROM session').get().n
async function post(path,body={},status=200){
  const headers={'Content-Type':'application/json',origin,cookie:[...jar.values()].join('; ')}
  const res=await auth.handler(new Request(origin+'/api/auth/'+path,
    {headers,method:'POST',body:JSON.stringify(body)}))
  for(const s of res.headers.getSetCookie()){
    const pair=s.split(';')[0]
    const [name,v]=pair.split('=')
    if(v)jar.set(name,pair)
    else jar.delete(name)
  }
  const data=await res.json()
  console.log(path,res.status,data.code??Object.keys(data).sort(compareFields).join(','),'sessions',rows())
  assert.equal(res.status,status)
  return data
}
const login=()=>post('sign-in/username',{username:'alice',password})
async function challenge(){
  const r=await login()
  assert.equal(r.twoFactorRedirect,true)
  assert.deepEqual(r.twoFactorMethods,['totp','otp'])
  assert.ok(cookie('two_factor')&&!cookie('session_token'))
  assert.equal(rows(),0)
}
await login()
const {totpURI,backupCodes}=await post('two-factor/enable',{password})
const secret=Buffer.from(base32.decode(new URL(totpURI).searchParams.get('secret'))).toString()
const {code}=await auth.api.generateTOTP({body:{secret}})
await post('two-factor/verify-totp',{code})
await post('sign-out')
await challenge()
const pending=new Map(jar)
await post('two-factor/send-otp')
await post('two-factor/verify-otp',{code:otp,trustDevice:true})
assert.ok(cookie('session_token')&&!cookie('two_factor'))
const trust=cookie('trust_device')
assert.ok(trust)
const first=jar.get(trust)
await post('sign-out')
jar=pending
await post('two-factor/verify-otp',{code:otp},401)
jar=new Map([[trust,first]])
assert.ok((await login()).user)
assert.ok(jar.get(trust)&&jar.get(trust)!==first)
await post('sign-out')
jar=new Map([[trust,first]])
await challenge()
await post('two-factor/verify-backup-code',{code:backupCodes[0],trustDevice:true})
assert.ok(jar.has(trust))
await post('sign-out')
db.prepare("UPDATE verification SET expiresAt=? WHERE identifier LIKE 'trust-device-%'")
  .run(new Date(0).toISOString())
await challenge()
db.prepare("UPDATE verification SET expiresAt=? WHERE identifier LIKE '2fa-%'")
  .run(new Date(0).toISOString())
await post('two-factor/verify-backup-code',{code:backupCodes[1]},401)
assert.equal(rows(),0)
console.log('1.7.32 pre-login and trusted device checks passed')
db.close()
