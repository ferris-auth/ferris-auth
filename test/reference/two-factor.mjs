import {compareFields} from './order.mjs'
import assert from 'node:assert/strict'
import {base32} from '@better-auth/utils/base32'
import {betterAuth} from 'better-auth'
import {twoFactor} from 'better-auth/plugins'
import {options,db,ids,password,versions} from './library.mjs'

assert.equal(versions['better-auth'],'1.7.32')
let otp
const plugin=twoFactor({otpOptions:{sendOTP:data=>{otp=data.otp}},
  backupCodeOptions:{storeBackupCodes:'encrypted'}})
const auth=betterAuth({...options,plugins:options.plugins.map(p=>p.id==='two-factor'?plugin:p)})
const jar=new Map()
async function call(path,body={},status=200,err,guest=false){
  const origin=options.baseURL
  const headers={'Content-Type':'application/json',origin,
    cookie:guest?'':[...jar.values()].join('; ')}
  const res=await auth.handler(new Request(origin+'/api/auth/'+path,
    {headers,method:'POST',body:JSON.stringify(body)}))
  for(const s of res.headers.getSetCookie()){
    const cookie=s.split(';')[0]
    if(!guest)jar.set(cookie.split('=')[0],cookie)
  }
  const data=await res.json().catch(()=>({}))
  console.log(path,res.status,data.code??Object.keys(data).sort(compareFields).join(','))
  assert.equal(res.status,status)
  if(err)assert.equal(data.code,err)
  return data
}
const post=(name,...args)=>call('two-factor/'+name,...args)
const send=()=>post('send-otp')
const verify=(code,...args)=>post('verify-otp',{code},...args)
await post('send-otp',{},401,'INVALID_TWO_FACTOR_COOKIE',true)
await call('sign-in/username',{username:'alice',password})
const {totpURI,backupCodes}=await post('enable',{password})
const secret=Buffer.from(base32.decode(new URL(totpURI).searchParams.get('secret'))).toString()
const {code}=await auth.api.generateTOTP({body:{secret}})
await post('verify-totp',{code})
const view=()=>auth.api.viewBackupCodes({body:{userId:ids.alice}})
assert.ok(JSON.stringify((await view()).backupCodes)===JSON.stringify(backupCodes))
console.log('server view',backupCodes.length)
await post('view-backup-codes',{},404)
const recover={code:backupCodes[0]}
await post('verify-backup-code',recover)
assert.ok(!(await view()).backupCodes.includes(recover.code))
await post('verify-backup-code',recover,401)
assert.deepEqual(await send(),{status:true})
assert.ok(/^\d{6}$/.test(otp))
const wrong=()=>verify(otp==='000000'?'111111':'000000',401,'INVALID_CODE')
await wrong()
const ok=await verify(otp)
assert.ok(ok.token&&ok.user.twoFactorEnabled)
await verify(otp,400,'OTP_HAS_EXPIRED')
await send()
db.prepare("UPDATE verification SET expiresAt=? WHERE identifier LIKE '2fa-otp-%'")
  .run(new Date(0).toISOString())
await verify(otp,400,'OTP_HAS_EXPIRED')
await send()
for(let i=0;i<5;i++)await wrong()
await verify(otp,400,'TOO_MANY_ATTEMPTS_REQUEST_NEW_CODE')
await post('disable',{password:'wrong'},400,'INVALID_PASSWORD')
const session=()=>db.prepare('SELECT id FROM session WHERE userId=?').get(ids.alice).id
const old=session()
assert.deepEqual(await post('disable',{password}),{status:true})
assert.ok(old!==session())
assert.equal(db.prepare('SELECT count(*) n FROM twoFactor').get().n,0)
await assert.rejects(view(),e=>e.body.code==='BACKUP_CODES_NOT_ENABLED')
console.log('1.7.32 two-factor checks passed')
db.close()
