import {createInterface} from 'node:readline'
import {origin} from '../reference/plugins.mjs'
import {setup} from './od-config.mjs'
import {randomUUIDv7} from 'node:crypto'
const {auth,db}=await setup()
const ctx=await auth.$context
const user=await ctx.internalAdapter.createUser({name:'Sample',username:'sample',displayUsername:'sample',
  email:'sample@example.invalid',emailVerified:true,role:'user',banned:false,twoFactorEnabled:false})
await ctx.internalAdapter.linkAccount({userId:user.id,accountId:user.id,providerId:'credential',
  password:await ctx.password.hash(process.env.FERRIS_TEST_PASSWORD)})
const org=randomUUIDv7(),now=new Date().toISOString()
db.prepare('INSERT INTO organization(id,name,slug,createdAt) VALUES(?,?,?,?)').run(org,'Home','home',now)
db.prepare('INSERT INTO member(id,userId,organizationId,role,createdAt) VALUES(?,?,?,?,?)')
  .run(randomUUIDv7(),user.id,org,'owner',now)
const jar=new Map()
function redact(k,v){
  return typeof v==='string'&&['key','token','start','prefix','secret','password'].includes(k)?'<redacted>':v
}
async function call(q){
  if(q.action){
    const sql={ban:'UPDATE user SET banned=1',leave:'DELETE FROM member',revoke:'DELETE FROM session'}[q.action]
    return sql?{ok:db.prepare(sql).run().changes===1}:{unsupported:true}
  }
  const headers={'content-type':'application/json'}
  if(q.origin!==null)headers.origin=q.origin??origin
  const cookie=q.cookie??[...jar.values()].join('; ')
  if(cookie)headers.cookie=cookie
  const res=await auth.handler(new Request(origin+q.path,{headers,method:q.method,body:JSON.stringify(q.body)}))
  let cookieSet=false,cookieCleared=false
  for(const line of res.headers.getSetCookie()){
    const pair=line.split(';')[0],key=pair.split('=')[0]
    const clear=pair===key+'='||/max-age=0(;|$)/i.test(line)
    if(clear)jar.delete(key)
    else jar.set(key,pair)
    if(key.endsWith('.session_token')){
      if(clear)cookieCleared=true
      else cookieSet=true
    }
  }
  const body=res.headers.get('content-type')?.includes('json')?await res.json():null
  return {status:res.status,body,cookieSet,cookieCleared}
}
for await(const line of createInterface({input:process.stdin})){
  console.log(JSON.stringify(await call(JSON.parse(line)),redact))
}
