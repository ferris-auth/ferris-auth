import {compareFields} from './order.mjs'
import assert from 'node:assert/strict'
import {auth,ids,password} from './library.mjs'
import {origin} from './plugins.mjs'

async function call(app,path,data,cookie){
 const h={origin,'content-type':'application/json',...(cookie?{cookie}:{})}
 return app.handler(new Request(origin+'/api/auth'+path,{headers:h,
   method:data?'POST':'GET',body:data?JSON.stringify(data):undefined}))
}
const session=(r)=>r.headers.getSetCookie().find(v=>v.split('=')[0].endsWith('fixture.session_token'))?.split(';')[0]
const login=(app,name,secret)=>call(app,'/sign-in/username',{username:name,password:secret})
const chiefReply=await login(auth,'chief',password)
assert.equal(chiefReply.status,200)
const chief=session(chiefReply)
const manager=session(await login(auth,'manager',password))
assert.ok(chief && manager)
const fields='banExpires banReason banned createdAt displayUsername email emailVerified id image name phoneNumber phoneNumberVerified role twoFactorEnabled updatedAt username'.split(' ')
async function get(path,cookie,status,code){
 const reply=await call(auth,path,undefined,cookie)
 assert.equal(reply.status,status,path)
 const raw=await reply.text()
 const data=raw?JSON.parse(raw):{}
 if(code) assert.equal(data.code,code)
 return data
}
const userPath='/admin/get-user?id='+ids.alice
const row=await get(userPath,chief,200)
assert.deepEqual(Object.keys(row).sort(compareFields),fields)
assert.equal(row.name,'alice')
await get('/admin/get-user?id=missing',chief,404,'USER_NOT_FOUND')
await get('/admin/get-user',chief,400,'VALIDATION_ERROR')
await get(userPath,manager,403,'YOU_ARE_NOT_ALLOWED_TO_GET_USER')
await get('/admin/list-users',manager,403,'YOU_ARE_NOT_ALLOWED_TO_LIST_USERS')
await get('/admin/list-users',undefined,401)
const search=await get('/admin/list-users?searchValue=AL&searchField=name&searchOperator=starts_with',chief,200)
assert.equal(search.total,1)
assert.deepEqual(search.users,[row])
const page=await get('/admin/list-users?filterField=role&filterValue=user&sortBy=name&sortDirection=desc&limit=1&offset=1',chief,200)
assert.deepEqual(page,{users:[row],total:2,limit:1,offset:1})
const expanded=await get('/admin/list-users?limit=101&unknown=1',chief,200)
assert.equal(expanded.limit,101)
const literal=await get('/admin/list-users?searchValue=%25',chief,200)
assert.equal(literal.total,0)
console.log('1.7.32 admin GET lookup, permissions, search and pagination passed')
