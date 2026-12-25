import {compareFields} from './order.mjs'
import assert from 'node:assert/strict'
import {DatabaseSync} from 'node:sqlite'
import {getMigrations} from 'better-auth/db/migration'
import {betterAuth} from 'better-auth'
import {options} from './library.mjs'
import {plugins,origin} from './plugins.mjs'

export async function profile(name){
  const database=new DatabaseSync(':memory:')
  const list=plugins(undefined,name!=='teams').filter(p=>name!=='core'&&!name.split('+').includes(p.id))
  const config={...options,plugins:list,database}
  await (await getMigrations(config)).runMigrations()
  const instance=betterAuth(config)
  try{await instance.$context}catch(error){database.close();throw error}
  const fields=[]
  const tables=database.prepare("SELECT name FROM sqlite_schema WHERE type='table'").all()
  for(const t of tables){
    const cols=database.prepare('select name from pragma_table_info(?)').all(t.name)
    fields.push(...cols.map(c=>t.name+'.'+c.name))
  }
  const api=Object.entries(instance.api).map(([key,e])=>({
    name:key,path:e.path??null,method:e.options?.method??null
  }))
  async function probe(path,method){
    const req=new Request(origin+path,{method,headers:{
      origin,'Content-Type':'application/json'},body:method==='POST'?'{}':undefined})
    const r=await instance.handler(req)
    return r.status
  }
  async function hint(){
    const user={name:'Probe',email:'probe@example.invalid',username:'probe',
      displayUsername:'probe',emailVerified:false,createdAt:new Date(),updatedAt:new Date()}
    const ctx=await instance.$context
    const row=await ctx.internalAdapter.createUser(user)
    const password=Buffer.from(crypto.getRandomValues(new Uint8Array(24))).toString('base64url')
    await ctx.internalAdapter.linkAccount({userId:row.id,accountId:row.id,
      providerId:'credential',password:await ctx.password.hash(password)})
    const res=await instance.handler(new Request(origin+'/api/auth/sign-in/username',{
      method:'POST',headers:{origin,'content-type':'application/json'},
      body:JSON.stringify({username:'probe',password})}))
    assert.equal(res.status,200)
    return res.headers.getSetCookie().some(c=>c.startsWith('__Host-fixture.last_used_login_method=username;'))
  }
  return {fields:fields.sort(compareFields),api,probe,hint,close:()=>database.close()}
}
