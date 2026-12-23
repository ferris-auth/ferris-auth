import { createHash,randomBytes,randomUUIDv7 } from 'node:crypto'
import { requireMcpAuth } from '@better-auth/mcp'
import assert from 'node:assert/strict'
import { origin,resource,scope } from './plugins.mjs'
import { auth,insert } from './library.mjs'
import { credentials } from './sample.mjs'
import { agent,rows,save } from './record.mjs'
import { clean } from './wire.mjs'

const call=agent('sample')
const handle=requireMcpAuth(auth,async()=>Response.json({tools:[]}),{resource,requiredScopes:[scope]})
async function tools(id,token){
  const res=await handle(new Request(resource,{method:'POST',
    headers:token?{Authorization:'Bearer '+token}:{}}))
  rows.push({id,method:'POST',path:'/mcp',status:res.status,bearer:!!token,
    response:clean(await res.json().catch(()=>null)),challenge:res.headers.has('www-authenticate')})
  assert.equal(res.status,token?200:401)
}
await tools('denied')
for(const name of ['oauth-protected-resource/mcp','oauth-authorization-server/api/auth']){
  await call(name,'',undefined,{path:'/.well-known/'+name})
}
const client_id='synthetic-client'
const redirect_uri='https://client.invalid/return'
insert('oauthClient',{id:randomUUIDv7(),clientId:client_id,name:'Synthetic',
  redirectUris:JSON.stringify([redirect_uri]),tokenEndpointAuthMethod:'none',
  requirePKCE:1,scopes:JSON.stringify([scope]),grantTypes:'["authorization_code"]',
  responseTypes:'["code"]',applicationType:'native',createdAt:new Date().toISOString()})
insert('oauthClientResource',{id:randomUUIDv7(),clientId:client_id,resourceId:resource})
const code_verifier=randomBytes(48).toString('base64url')
const params=new URLSearchParams({client_id,redirect_uri,response_type:'code',scope,resource,
  state:'synthetic-state',code_challenge_method:'S256',
  code_challenge:createHash('sha256').update(code_verifier).digest('base64url')})
const route='oauth2/authorize?'+params
await call('signed-out',route)
await call('login','sign-in/username',credentials)
const {location}=await call('authorize',route)
const oauth_query=new URL(location,origin).search.slice(1)
const {raw}=await call('consent','oauth2/consent',{accept:true,oauth_query})
const code=new URL(raw.url).searchParams.get('code')
const token=await call('token','oauth2/token',new URLSearchParams({
  grant_type:'authorization_code',client_id,redirect_uri,code,code_verifier,resource}))
assert.equal(token.status,200)
await tools('authorized',token.raw.access_token)
assert.ok(!JSON.stringify(rows).includes(token.raw.access_token))
save('mcp')
