import assert from 'node:assert/strict'
import {auth, company, db, ids, options, password, versions} from './library.mjs'

assert.equal(versions['better-auth'],'1.7.32')
company()
const url=options.baseURL+'/api/auth/'
const login=(username, supplied)=>auth.handler(new Request(url+'sign-in/username',{
  method:'POST',headers:{origin:options.baseURL,'content-type':'application/json'},
  body:JSON.stringify({username,password:supplied})}))
const current=await login('alice',password)
assert.equal(current.status,200)
const cookie=current.headers.getSetCookie().map(s=>s.split(';')[0]).join('; ')
const ban=db.prepare('UPDATE user SET banned=1,banReason=?,banExpires=? WHERE id=?')
const state=db.prepare('SELECT banned,banReason,banExpires FROM user WHERE id=?')
const chief=await login('chief',password)
assert.equal(chief.status,200)
const chiefCookie=chief.headers.getSetCookie().map(s=>s.split(';')[0]).join('; ')
const blocked=await auth.handler(new Request(url+'admin/ban-user',{
  method:'POST',headers:{origin:options.baseURL,cookie:chiefCookie,'content-type':'application/json'},
  body:JSON.stringify({userId:ids.alice,banReason:'fixture',banExpiresIn:60})}))
assert.equal(blocked.status,200)
const denied=await login('alice',password)
assert.equal(denied.status,403)
assert.equal((await denied.json()).code,'BANNED_USER')
assert.equal(denied.headers.has('set-cookie'),false)
ban.run('fixture',new Date(1).toISOString(),ids.alice)
assert.equal((await login('alice','incorrect synthetic password')).status,401)
assert.equal(state.get(ids.alice).banned,1)
const success=await login('alice',password)
assert.equal(success.status,200)
assert.equal(success.headers.has('set-cookie'),true)
assert.deepEqual({...state.get(ids.alice)},{banned:0,banReason:null,banExpires:null})
assert.equal(await (await auth.handler(new Request(url+'get-session',{headers:{cookie}}))).json(),null)
console.log('Pinned admin expired-ban: valid login clears persisted ban, failed login does not, old session stays revoked')
