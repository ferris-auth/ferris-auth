import {profile} from './profile.mjs'
import {enabled} from './library.mjs'
import assert from 'node:assert/strict'
const examples={
  username:['POST','/sign-in/username'],
  'phone-number':['POST','/phone-number/send-otp'],
  admin:['GET','/admin/list-users'],
  organization:['GET','/organization/list'],
  teams:['GET','/organization/list-teams'],
  'two-factor':['POST','/two-factor/enable'],
  passkey:['GET','/passkey/list-user-passkeys'],
  'api-key':['GET','/api-key/list'],
  jwt:['GET','/jwks'],
  'oauth-provider':['GET','/.well-known/oauth-authorization-server']
}
export async function registration(){
  const all=await profile('all')
  const noMcp=await profile('oauth-provider')
  await assert.rejects(profile('jwt'),{message:'jwt_config'})
  const checks=[]
  try{
    for(const omit of ['core',...enabled.map(p=>p.id),'teams']){
      const full=omit==='jwt'?noMcp:all
      const off=await profile(omit==='jwt'?'jwt+oauth-provider':omit)
      try{
        const removed=full.api.filter(a=>!off.api.some(b=>b.name===a.name))
        const added=off.api.filter(a=>!full.api.some(b=>b.name===a.name))
        const check={omit,baseline:full===all?"all":"without-mcp",removed,added,
          removedFields:full.fields.filter(x=>!off.fields.includes(x)),
          addedFields:off.fields.filter(x=>!full.fields.includes(x)),requests:[]}
        if(examples[omit]){
          const [method,route]=examples[omit]
          const path='/api/auth'+route
          assert.ok(removed.some(e=>e.path===route),omit)
          check.requests.push({method,path})
        }
        if(omit==='oauth-provider'){
          check.requests.push({method:'GET',path:'/.well-known/oauth-protected-resource/mcp'})
        }
        if(omit==='last-login-method'){
          check.usernameHint={enabled:await full.hint(),disabled:await off.hint()}
          assert.deepEqual(check.usernameHint,{enabled:true,disabled:false})
          assert.equal(removed.length+check.removedFields.length,0)
        }
        for(const r of check.requests){
          r.enabled=await full.probe(r.path,r.method)
          r.disabled=await off.probe(r.path,r.method)
          assert.notEqual(r.enabled,404,omit)
          assert.equal(r.disabled,404,omit)
        }
        console.log(omit,removed.length,check.removedFields.length)
        checks.push(check)
      }finally{off.close()}
    }
    return {fields:all.fields,checks,invalid:[{omit:"jwt",baseline:"all",error:"jwt_config"}]}
  }finally{all.close();noMcp.close()}
}
