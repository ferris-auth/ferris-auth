import assert from 'node:assert/strict'
import {randomUUIDv7} from 'node:crypto'
import {betterAuth} from 'better-auth'
import {organization} from 'better-auth/plugins'
import {db,ids,insert,options,password} from './library.mjs'
import {origin} from './plugins.mjs'

const app=betterAuth({...options,plugins:options.plugins.map(p=>p.id==='organization'
  ?organization({teams:{enabled:true}}):p)})
async function send(path,data,cookie=''){
 const r=await app.handler(new Request(origin+'/api/auth/'+path,{
  method:data?'POST':'GET',headers:{origin,cookie,'content-type':'application/json'},
  body:data?JSON.stringify(data):undefined
 }))
 return {status:r.status,body:await r.json(),cookies:r.headers.getSetCookie()}
}
async function session(username){
 const r=await send('sign-in/username',{username,password})
 assert.equal(r.status,200)
 return r.cookies.find(c=>c.startsWith('__Secure-fixture.session_token=')).split(';')[0]
}
const owner=await session('chief')
const created=await send('organization/create',{name:'Default',slug:'default'},owner)
assert.equal(created.status,200)
const org=created.body.id
const read=(path,cookie=owner)=>send('organization/'+path,undefined,cookie)
const listing=await read('list-teams')
const full=await read('get-full-organization')
assert.equal(listing.status,200)
assert.equal(full.status,200)
assert.equal(Object.hasOwn(listing.body[0],'memberCount'),false)
assert.equal(full.body.teams[0].id,listing.body[0].id)
assert.equal(full.body.teams[0].memberCount,1)
assert.equal(listing.body[0].updatedAt,null)
console.log('1.7.32 full detail adds memberCount, list omits it')
const member=await session('bob')
insert('member',{id:randomUUIDv7(),userId:ids.bob,organizationId:org,role:'member',createdAt:new Date().toISOString()})
assert.equal((await send('organization/set-active',{organizationId:org},member)).status,200)
const denied=await send('organization/create-team',{name:'Forbidden'},member)
assert.equal(denied.status,403)
assert.equal(denied.body.code,'YOU_ARE_NOT_ALLOWED_TO_CREATE_TEAMS_IN_THIS_ORGANIZATION')
assert.equal(denied.body.message,'You are not allowed to create teams in this organization')
console.log('denied',denied.status,denied.body.code,denied.body.message)
