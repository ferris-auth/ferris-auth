import { db,ids,messages } from './library.mjs'
import { clean,client } from './wire.mjs'
import { action,credentials } from './sample.mjs'
import { writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const models=['session','member','team','teamMember','apikey','passkey','twoFactor',
  'verification','oauthConsent','oauthAccessToken','oauthRefreshToken']
export const rows=[]
function state(){
  const counts=Object.fromEntries(models.map(t=>[t,db.prepare(
    'select count(*) n from "'+t+'"').get().n]))
  const sessions=db.prepare('select userId,activeOrganizationId,activeTeamId from session order by rowid').all()
  const users=db.prepare('select username,role,banned,twoFactorEnabled from user order by rowid').all()
  return {counts,sessions,users,sms:messages.length}
}
export function control(name){
  rows.push({id:'control.'+name,action:name,result:action(name),state:state()})
}
export function agent(actor){
  const call=client()
  return async function send(id,path,body,options={}){
    const method=body===undefined?'GET':'POST'
    const req={method,path:'/api/auth/'+path,body,...options}
    const {result,cookies,raw,location}=await call(req)
    const request=clean(body instanceof URLSearchParams?Object.fromEntries(body):body)
    if(request?.code)request.code='<redacted>'
    if(request?.oauth_query)request.oauth_query='<redacted>'
    if(request?.response)request.response='<webauthn>'
    const [route,query]=req.path.split('?')
    const params=query?clean(Object.fromEntries(new URLSearchParams(query))):undefined
    const redirect=location?new URL(location,'https://console.example.test'):null
    rows.push({id,actor,method,path:route,query:params,body:request,...options,
      ...{response:result.body,status:result.status,cookieSet:result.cookieSet,
      cookieCleared:result.cookieCleared,cookies,location:redirect?.pathname},state:state()})
    console.log(id,result.status,result.body?.code??'')
    return {raw,location,status:result.status}
  }
}
export function save(file){
  assert.equal(rows.length,new Set(rows.map(r=>r.id)).size)
  const json=rows.map(r=>JSON.stringify(r)).join('\n')+'\n'
  for(const msg of messages)assert.ok(!json.includes('"'+msg.code+'"'))
  assert.ok(!json.includes(credentials.password))
  writeFileSync(file+'.jsonl',json,{mode:0o600})
}
