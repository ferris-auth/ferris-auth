import assert from 'node:assert/strict'
import {db,ids,password,options} from './library.mjs'
import {origin} from './plugins.mjs'
import {DatabaseSync} from 'node:sqlite'
import {betterAuth} from 'better-auth'
import {lastLoginMethod,username} from 'better-auth/plugins'
import {getMigrations} from 'better-auth/db/migration'

async function call(app,path,data,cookie){
 const h={origin,'content-type':'application/json',...(cookie?{cookie}:{})}
 return app.handler(new Request(origin+'/api/auth'+path,{headers:h,
   method:data?'POST':'GET',body:data?JSON.stringify(data):undefined}))
}
const session=(r)=>r.headers.getSetCookie().find(v=>v.split('=')[0].endsWith('fixture.session_token'))?.split(';')[0]
const login=(app,name,secret)=>call(app,'/sign-in/username',{username:name,password:secret})
assert.equal(db.prepare("SELECT count(*) AS n FROM pragma_table_info('user') WHERE name='lastLoginMethod'").get().n,0)
const database=new DatabaseSync(':memory:')
const config={...options,database,plugins:[username(),lastLoginMethod({
 cookieName:'__Host-fixture.last_used_login_method',storeInDatabase:true})]}
await (await getMigrations(config)).runMigrations()
const copy=betterAuth(config)
for(const table of ['user','account']){
 const row=db.prepare('SELECT * FROM '+table+' WHERE '+(table==='user'?'id':'userId')+'=?').get(ids.chief)
 for(const key of Object.keys(row)) if(!database.prepare("SELECT name FROM pragma_table_info(?) WHERE name=?").get(table,key)) delete row[key]
 const cols=Object.keys(row).map(x=>'"'+x+'"')
 database.prepare('INSERT INTO '+table+'('+cols.join(',')+') VALUES ('+cols.map(()=>'?')+')')
   .run(...Object.values(row))
}
const method=()=>database.prepare('SELECT lastLoginMethod FROM user').get().lastLoginMethod
assert.equal(method(),null)
assert.equal((await login(copy,'chief','wrong-fixture-password')).status,401)
assert.equal(method(),null)
const ok=await login(copy,'chief',password)
assert.equal(ok.status,200)
assert.equal(method(),'username')
assert.ok(ok.headers.getSetCookie().some(c=>c.includes('last_used_login_method=username;')))
const out=await call(copy,'/sign-out',{},session(ok))
assert.equal(out.status,200)
assert.equal(method(),'username')
console.log('1.7.32 cookie-only schema and optional DB storage passed failure, sign-in, sign-out')
