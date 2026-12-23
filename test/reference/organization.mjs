import { agent,save } from './record.mjs'
import { credentials } from './sample.mjs'
import { ids,password } from './library.mjs'
import assert from 'node:assert/strict'

const call=agent('sample')
const other=agent('bob')
await call('owner.login','sign-in/username',credentials)
await other('member.login','sign-in/username',{username:'bob',password})
await call('org.list','organization/list')
await call('org.blocked','organization/create',{name:'Second',slug:'second'})
const organizationId=ids.org
const query='?organizationId='+organizationId
await call('org.select','organization/set-active',{organizationId})
await call('org.member','organization/get-active-member')
await call('org.members','organization/list-members'+query)
const base={name:'Fixture',organizationId}
await other('team.denied','organization/create-team',base)
const {raw:team,status}=await call('team.create','organization/create-team',base)
assert.equal(status,200)
const teamId=team.id
await call('team.list','organization/list-teams'+query)
await call('team.rename','organization/update-team',{teamId,data:{name:'Renamed'}})
const seat={teamId,userId:ids.bob}
await call('team.add','organization/add-team-member',seat)
await call('team.duplicate','organization/add-team-member',seat)
await call('team.members','organization/list-team-members?teamId='+teamId)
await call('team.remove','organization/remove-team-member',seat)
await call('org.personal','organization/set-active',{organizationId:null})
for(const username of ['manager','chief']){
  const admin=agent(username)
  await admin(username+'.login','sign-in/username',{username,password})
  await admin(username+'.permission','admin/has-permission',{permissions:{user:['set-role']}})
  await admin(username+'.list','admin/list-users')
}
save('organization')
