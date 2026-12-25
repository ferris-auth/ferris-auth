import {compareFields} from './order.mjs'
import assert from 'node:assert/strict'
import {base32} from '@better-auth/utils/base32'
import {auth,db,password,versions,options} from './library.mjs'
assert.equal(versions['better-auth'],'1.7.32')
const origin=options.baseURL
const jar=new Map()
const sessions=()=>db.prepare('SELECT count(*) n FROM session').get().n
async function post(name,body,status=200,code){
  const path=name.startsWith('/')?name:'/two-factor/'+name
  const headers={'Content-Type':'application/json',origin,cookie:[...jar.values()].join('; ')}
  const res=await auth.handler(new Request(origin+'/api/auth'+path,
    {headers,method:'POST',body:JSON.stringify(body)}))
  for(const s of res.headers.getSetCookie()){
    const pair=s.split(';')[0], [n,v]=pair.split('=')
    if(v)jar.set(n,pair)
    else jar.delete(n)
  }
  const data=await res.json()
  assert.equal(res.status,status)
  if(code)assert.equal(data.code,code)
  console.log(name,res.status,code??Object.keys(data).sort(compareFields).join(','),'sessions',sessions())
  return data
}
const pass={password}
const bad={password:'wrong'}
const wrong={code:'invalid'}
const login=()=>post('/sign-in/username',{username:'alice',password})
for(const p of ['enable','get-totp-uri','generate-backup-codes','disable'])
  await post(p,pass,401,'UNAUTHORIZED')
for(const p of ['verify-totp','verify-backup-code','verify-otp'])
  await post(p,wrong,401,'INVALID_TWO_FACTOR_COOKIE')
await login()
const uri='get-totp-uri', rotate='generate-backup-codes', backup='verify-backup-code'
await post(uri,pass,400,'TOTP_NOT_ENABLED')
await post(rotate,pass,400,'TWO_FACTOR_NOT_ENABLED')
await post('verify-totp',wrong,400,'TOTP_NOT_ENABLED')
await post(backup,wrong,400,'BACKUP_CODES_NOT_ENABLED')
for(const p of ['enable','disable',uri,rotate,'verify-totp','verify-otp',backup])
  await post(p,{},400,'VALIDATION_ERROR')
await post(backup,{...wrong,disableSession:'invalid'},400,'VALIDATION_ERROR')
await post('verify-totp',{...wrong,trustDevice:3},400,'VALIDATION_ERROR')
await post('enable',{...pass,method:'otp'},400,'OTP_NOT_CONFIGURED')
await post('enable',bad,400,'INVALID_PASSWORD')
const start=await post('enable',pass)
await post(uri,bad,400,'INVALID_PASSWORD')
await post(rotate,pass,400,'TWO_FACTOR_NOT_ENABLED')
await post('verify-totp',wrong,401,'INVALID_CODE')
const seed=new URL(start.totpURI).searchParams.get('secret')
const secret=Buffer.from(base32.decode(seed)).toString()
const {code}=await auth.api.generateTOTP({body:{secret}})
await post('verify-totp',{code})
await post(rotate,bad,400,'INVALID_PASSWORD')
await post('enable',pass,400,'TOTP_ALREADY_ENABLED')
await post(backup,wrong,401,'INVALID_BACKUP_CODE')
const proof=i=>({code:start.backupCodes[i],disableSession:true,trustDevice:true})
await post(backup,proof(0))
await post(backup,proof(0),401,'INVALID_BACKUP_CODE')
await post('/sign-out',{})
assert.equal((await login()).twoFactorRedirect,true)
assert.equal(sessions(),0)
await post(backup,{...wrong,disableSession:true},401,'INVALID_BACKUP_CODE')
const verified=await post(backup,proof(1))
assert.deepEqual(Object.keys(verified),['user'])
const keys=Object.keys(verified.user).filter(k=>!k.startsWith('phoneNumber')).sort(compareFields).join(' ')
assert.equal(keys,'banExpires banReason banned createdAt displayUsername email emailVerified id image name role twoFactorEnabled updatedAt username')
console.log('Shared user fields',keys)
assert.equal(sessions(),0)
assert.ok(![...jar.keys()].some(k=>/\.(trust_device|session_token)$/.test(k)))
await post(backup,proof(2),401,'INVALID_TWO_FACTOR_COOKIE')
assert.equal(sessions(),0)
console.log('1.7.32 response and session suppression checks passed')
db.close()
