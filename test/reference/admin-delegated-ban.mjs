import assert from 'node:assert/strict'
import {betterAuth} from 'better-auth'
import {admin} from 'better-auth/plugins'
import {adminAc, defaultAc, userAc} from 'better-auth/plugins/admin/access'
import {company, ids, options, password, versions} from './library.mjs'

assert.equal(versions['better-auth'],'1.7.32')
company()
const banOnly=defaultAc.newRole({user:['ban']})
const service=betterAuth({...options,plugins:options.plugins.map(p=>p.id==='admin'
  ? admin({roles:{superadmin:adminAc,admin:banOnly,user:userAc},adminRoles:['superadmin','admin']})
  : p)})
async function post(path,body,cookie='') {
  return service.handler(new Request(options.baseURL+'/api/auth/'+path,{
    method:'POST',headers:{origin:options.baseURL,cookie,'content-type':'application/json'},
    body:JSON.stringify(body)}))
}
const session=await post('sign-in/username',{username:'manager',password})
assert.equal(session.status,200)
const jar=session.headers.getSetCookie().map(v=>v.split(';')[0]).join('; ')
for(const [verb,allowed] of [['ban',true],['list',false],['set-role',false]]) {
  const result=await post('admin/has-permission',{permissions:{user:[verb]}},jar)
  assert.equal(result.status,200)
  assert.equal((await result.json()).success,allowed)
}
assert.equal((await post('admin/ban-user',{userId:ids.manager},jar)).status,400)
for(const [path,flag] of [['ban-user',true],['unban-user',false]]) {
  const detail=await post('admin/'+path,{userId:ids.alice},jar)
  assert.equal(detail.status,200)
  assert.equal((await detail.json()).user.banned,flag)
}
assert.equal((await post('admin/set-role',{userId:ids.alice,role:'superadmin'},jar)).status,403)
console.log('Pinned admin delegation: ban and unban allowed, self-ban and role writes denied')
