// Run with the locked 1.7.32 JS packages from test/reference.
// All requests stay inside Better Auth's handler. No mail transport.
import assert from 'node:assert/strict'
import { client } from './wire.mjs'
import { ids, password, db } from './library.mjs'
import { credentials } from './sample.mjs'

let requests = 0
function actor() {
  const send = client()
  return async (path, body, expected = 200) => {
    const method = body === undefined ? 'GET' : 'POST'
    const {result,raw} = await send({method,path:'/api/auth/'+path,body})
    assert.equal(result.status, expected, path.split('?')[0])
    requests++
    return raw
  }
}
const owner = actor()
const invitee = actor()
await owner('sign-in/username', credentials)
await invitee('sign-in/username', {username:'manager',password})
const organizationId = ids.org
await owner('organization/set-active', {organizationId})
const team = await owner('organization/create-team', {name:'Lab', organizationId})
const teamId = team.id
const data = {email:'MANAGER@example.invalid',role:'member',teamId,organizationId}
const send = 'organization/invite-member'
const create = async () => {
  const sent = await owner(send,data)
  assert.equal(sent.email,'manager@example.invalid')
  assert.equal(sent.status,'pending')
  assert.equal(sent.teamId,teamId)
  return {invitationId:sent.id}
}
const cancel = await create()
await owner(send,data,400)
const same = await owner(send,{...data,resend:true,role:'admin'})
assert.equal(same.id,cancel.invitationId)
assert.equal(same.role,'member')
assert.equal((await owner('organization/cancel-invitation',cancel)).status,'canceled')
const accept = 'organization/accept-invitation'
await invitee(accept,cancel,400)
const reject = await create()
const refused = await invitee('organization/reject-invitation',reject)
assert.equal(refused.invitation.status,'rejected')
assert.equal(refused.member,null)
const grant = await create()
const inbox = await invitee('organization/list-user-invitations')
assert.equal(inbox.length,1)
assert.equal(inbox[0].organizationName,'Home')
assert.equal(inbox[0].id,grant.invitationId)
const link = await invitee('organization/get-invitation?id='+grant.invitationId)
assert.equal(link.organizationSlug,'home')
assert.equal(link.inviterEmail,credentials.username+'@example.invalid')
await owner(accept,grant,403)
const accepted = await invitee(accept,grant)
assert.equal(accepted.invitation.status,'accepted')
assert.equal(accepted.member.organizationId,organizationId)
assert.equal(accepted.member.userId,ids.manager)
await invitee(accept,grant,400)
const active = await invitee('get-session')
assert.equal(active.session.activeOrganizationId,organizationId)
assert.equal(active.session.activeTeamId,teamId)
assert.equal((await invitee('organization/set-active-team',{})).id,teamId)
assert.equal(await invitee('organization/set-active-team',{teamId:null}),null)
await invitee('organization/set-active-team',{teamId})
const seat = {teamId,userId:ids.manager}
await owner('organization/add-team-member',seat)
await owner('organization/remove-team-member',seat)
const absent = await owner('organization/remove-team-member',seat,400)
assert.equal(absent.code,'USER_IS_NOT_A_MEMBER_OF_THE_TEAM')
assert.equal(db.prepare('select memberCount from team where id=?').get(teamId).memberCount,0)
console.log('Native invitation and team checks passed',requests)
