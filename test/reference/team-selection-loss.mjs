// Run via node --input-type=module from the pinned test/reference directory.
import assert from 'node:assert/strict'
import { randomUUIDv7 } from 'node:crypto'
import { betterAuth } from 'better-auth'
import { organization } from 'better-auth/plugins'
import { ids, insert, options, password, versions } from './library.mjs'
import { origin } from './plugins.mjs'

assert.equal(versions['better-auth'], '1.7.32')
const app = betterAuth({
  ...options,
  plugins: options.plugins.map(p => p.id === 'organization'
    ? organization({ teams: { enabled: true } }) : p)
})

function client() {
  let cookie
  return async (path, data, expected = 200) => {
    const response = await app.handler(new Request(origin + '/api/auth/' + path, {
      method: data === undefined ? 'GET' : 'POST',
      headers: { origin, 'content-type': 'application/json', ...(cookie ? { cookie } : {}) },
      body: data === undefined ? undefined : JSON.stringify(data)
    }))
    assert.equal(response.status, expected, path)
    const issued = response.headers.getSetCookie()
      .find(value => value.startsWith('__Secure-fixture.session_token='))
    if (issued) cookie = issued.split(';')[0]
    return response.json()
  }
}

const owner = client()
const member = client()
const routes = 'organization/'
const select = routes + 'set-active-team'
const members = routes + 'list-team-members'
const active = async () => (await member('get-session')).session.activeTeamId
await owner('sign-in/username', { username: 'chief', password })
const org = await owner(routes + 'create', { name: 'Teams Fixture', slug: 'teams-fixture' })
const team = (await owner(routes + 'list-teams'))[0]
insert('member', {
  id: randomUUIDv7(), organizationId: org.id, userId: ids.bob,
  role: 'member', createdAt: new Date().toISOString()
})
const seat = { teamId: team.id, userId: ids.bob }
await owner(routes + 'add-team-member', seat)
await member('sign-in/username', { username: 'bob', password })
await member(routes + 'set-active', { organizationId: org.id })
assert.equal(await member(select, {}), null)
assert.equal(await member(select, { teamId: '' }), null)
assert.equal((await member(select, { teamId: ' ' }, 400)).code, 'TEAM_NOT_FOUND')
assert.equal((await member(select, { teamId: team.id })).id, team.id)
assert.equal((await member(select, {})).id, team.id)
assert.equal((await member(select, { teamId: '' })).id, team.id)
assert.equal(await active(), team.id)
assert.equal((await member(members)).length, 2)

assert.deepEqual(await owner(routes + 'remove-team-member', seat), {
  message: 'Team member removed successfully.'
})
assert.equal(await active(), team.id)
for (const path of [members, members + '?teamId=' + team.id]) {
  const result = await member(path, undefined, 400)
  assert.equal(result.code, 'USER_IS_NOT_A_MEMBER_OF_THE_TEAM')
  assert.ok(!Object.hasOwn(result, 'members'))
}
for (const input of [{}, { teamId: '' }, { teamId: team.id }]) {
  assert.equal((await member(select, input, 403)).code, 'USER_IS_NOT_A_MEMBER_OF_THE_TEAM')
}
assert.equal((await owner(routes + 'remove-team-member', seat, 400)).code,
  'USER_IS_NOT_A_MEMBER_OF_THE_TEAM')
assert.equal(await active(), team.id)
await owner(routes + 'add-team-member', seat)
assert.equal((await member(members)).length, 2)
assert.equal(await member(select, { teamId: null }), null)
assert.equal(await active(), null)
assert.equal(await member(select, { teamId: '' }), null)
assert.equal((await member(members, undefined, 400)).code, 'YOU_DO_NOT_HAVE_AN_ACTIVE_TEAM')
console.log('1.7.32: blank equals omitted, stale selection cannot access a removed seat, rejoin restores access, null clears')
