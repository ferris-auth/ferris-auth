import { agent,save } from './record.mjs'
import { credentials } from './sample.mjs'
import {createHash} from "node:crypto"
import { db,ids,password } from './library.mjs'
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
const memberKey=createHash('sha256').update(JSON.stringify([teamId,ids.bob])).digest('base64url')
function verifySeat(present){
  const stored=db.prepare("select membershipKey from teamMember where teamId=? and userId=?").get(teamId,ids.bob)
  assert.equal(stored?.membershipKey,present?memberKey:undefined)
  const actual=db.prepare("select count(*) n from teamMember where teamId=?").get(teamId).n
  assert.equal(db.prepare("select memberCount n from team where id=?").get(teamId).n,actual)
}
await call('team.add','organization/add-team-member',seat)
verifySeat(true)
await call('team.duplicate','organization/add-team-member',seat)
verifySeat(true)
await call('team.members','organization/list-team-members?teamId='+teamId)
await call('team.remove','organization/remove-team-member',seat)
verifySeat(false)
await call('org.personal','organization/set-active',{organizationId:null})
for(const username of ['manager','chief']){
  const admin=agent(username)
  await admin(username+'.login','sign-in/username',{username,password})
  await admin(username+'.permission','admin/has-permission',{permissions:{user:['set-role']}})
  await admin(username+'.list','admin/list-users')
}
save('organization')
