import {compareFields} from './order.mjs'
import assert from 'node:assert/strict'
import {createHash,randomUUIDv7} from 'node:crypto'
import {betterAuth} from 'better-auth'
import {mcp} from '@better-auth/mcp'
import {db,insert,options} from './library.mjs'
import {credentials} from './sample.mjs'
import {origin,resource,scope} from './plugins.mjs'

const fixture='fixture-client'
const callback='https://client.example.test/callback'
insert('oauthClient',{id:randomUUIDv7(),clientId:fixture,name:'Example',
  redirectUris:JSON.stringify([callback]), tokenEndpointAuthMethod:'none',
  requirePKCE:1, scopes:JSON.stringify([scope]), grantTypes:'["authorization_code"]',
  responseTypes:'["code"]', applicationType:'native', createdAt:new Date().toISOString()})
insert('oauthClientResource',{id:randomUUIDv7(),clientId:fixture,resourceId:resource})
const app=betterAuth({...options, plugins:[
  ...options.plugins.filter(p=>p.id!=='oauth-provider'),
  mcp({resource,scopes:[scope],loginPage:'/login',consentPage:'/identity/consent',
    grantTypes:['authorization_code'],allowPublicClientPrelogin:true})
]})

function request(path,body,cookie){
  const headers=new Headers({origin})
  if(cookie)headers.set('cookie',cookie)
  if(body)headers.set('content-type','application/json')
  return app.handler(new Request(origin+'/api/auth/'+path,{headers,
    method:body?'POST':'GET',body:JSON.stringify(body)}))
}

const authorization=new URLSearchParams({client_id:fixture,redirect_uri:callback,
  response_type:'code',resource,scope,state:'fixture',
  code_challenge:createHash('sha256').update('p'.repeat(64)).digest('base64url'),
  code_challenge_method:'S256'})
const initial=await request('oauth2/authorize?'+authorization)
assert.equal(initial.status,302)
assert.ok(initial.headers.get('location').startsWith('/login?'))
const query=new URL(initial.headers.get('location'),origin).search.slice(1)
assert.ok(new URLSearchParams(query).has('sig'))
const login=await request('sign-in/username',credentials)
assert.equal(login.status,200)
const cookie=login.headers.getSetCookie().find(v=>v.includes('.session_token=')).split(';')[0]

const result=await request('oauth2/authorize?'+authorization,undefined,cookie)
assert.equal(result.status,302)
assert.ok(result.headers.get('location').startsWith('/identity/consent?'))
for(const response of [initial,result]){
  const target=new URL(response.headers.get('location'),origin).searchParams
  for(const [name,value] of authorization)assert.equal(target.get(name),value)
  assert.ok(target.has('sig'))
  assert.ok(!target.has('code'))
}
const results={}
for(const flag of ['selected','created','postLogin']){
  const r=await request('oauth2/continue',{oauth_query:query,[flag]:true},cookie)
  assert.equal(r.status,200)
  const payload=await r.json()
  assert.deepEqual(Object.keys(payload).sort(compareFields),['redirect','url'])
  assert.equal(payload.redirect,true)
  assert.ok(payload.url.startsWith('/identity/consent?'), 'Expected a root-relative consent URL')
  const signed=new URL(payload.url,origin).searchParams
  for(const [name,value] of authorization)assert.equal(signed.get(name),value)
  assert.ok(signed.has('sig'))
  assert.ok(!signed.has('code'))
  results[flag]=r.status
}
assert.equal(db.prepare('select count(*) as count from oauthConsent').get().count,0)
console.log(JSON.stringify({upstream:'1.7.32',loginGet:initial.status,consentGet:result.status,results}))
