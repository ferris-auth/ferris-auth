import assert from 'node:assert/strict'
import { betterAuth } from 'better-auth'
import { mcp } from '@better-auth/mcp'
import { db,options } from './library.mjs'
import { credentials } from './sample.mjs'
import { origin,resource,scope } from './plugins.mjs'

const auth=betterAuth({...options,plugins:[...options.plugins.filter(p=>p.id!=='oauth-provider'),
  mcp({resource,scopes:[scope],loginPage:'/login',consentPage:'/identity/consent',
    grantTypes:['authorization_code'],clientPrivileges:({user})=>user?.username==='sample'})
]})
const login=await auth.handler(new Request(origin+'/api/auth/sign-in/username',{
  method:'POST',headers:{origin,'content-type':'application/json'},
  body:JSON.stringify(credentials)
}))
assert.equal(login.status,200)
const cookie=login.headers.getSetCookie().find(v=>v.includes('.session_token=')).split(';')[0]
const headers=new Headers({origin,cookie})
const body={client_name:'Fixture',redirect_uris:['https://client.example.test/callback'],
  token_endpoint_auth_method:'none',scope}
const links=db.prepare('SELECT COUNT(*) AS count FROM oauthClientResource WHERE clientId=?')

const statuses=[]
for(const input of [body,{...body,resources:[]}]){
  const r=await auth.api.adminCreateOAuthClient({headers,body:input,asResponse:true})
  assert.equal(r.status,201)
  const client=await r.json()
  for(const [key,value] of Object.entries(body))assert.deepEqual(client[key],value)
  assert.deepEqual(client.resources,[resource])
  assert.ok(!Object.hasOwn(client,'client_secret'))
  assert.equal(links.get(client.client_id).count,1)
  statuses.push(r.status)
}

const invalid=await auth.api.adminCreateOAuthClient({headers,asResponse:true,
  body:{...body,resources:[origin+'/unknown']}})
assert.equal(invalid.status,400)
assert.equal((await invalid.json()).error,'invalid_target')
console.log(JSON.stringify({upstream:'1.7.32',statuses,defaultResource:resource,linkRows:1,
  unknownResource:invalid.status}))
