// Run with node --input-type=module from the pinned test/reference directory.
import assert from 'node:assert/strict'
import { randomUUIDv7 } from 'node:crypto'
import { betterAuth } from 'better-auth'
import { organization } from 'better-auth/plugins'
import { options, password, versions } from './library.mjs'
import { origin } from './plugins.mjs'

assert.equal(versions['better-auth'], '1.7.32')
const app = betterAuth({
  ...options,
  plugins: options.plugins.map(p => p.id === 'organization'
    ? organization({ teams: { enabled: true } }) : p)
})
let cookie
async function call(path, data, status = 200) {
  const response = await app.handler(new Request(origin + '/api/auth/' + path, {
    method: data === undefined ? 'GET' : 'POST',
    headers: { origin, 'content-type': 'application/json', ...(cookie ? {cookie} : {}) },
    body: data === undefined ? undefined : JSON.stringify(data)
  }))
  assert.equal(response.status, status, path)
  const session = response.headers.getSetCookie().find(v => v.startsWith('__Secure-fixture.session_token='))
  if (session) cookie = session.split(';')[0]
  return { body: await response.json(), sessionCookie: session !== undefined }
}
const active = async () => (await call('get-session')).body.session.activeOrganizationId
const select = 'organization/set-active'
await call('sign-in/username', { username: 'chief', password })
const a = (await call('organization/create', { name: 'Alpha', slug: 'alpha' })).body
const b = (await call('organization/create', { name: 'Beta', slug: 'beta' })).body
assert.equal(await active(), b.id)
const current = await call(select, {})
assert.equal(current.body.id, b.id)
assert.equal(current.sessionCookie, true)
assert.equal((await call(select, { organizationId: '', organizationSlug: '' })).body.id, b.id)
assert.equal((await call(select, { organizationId: a.id, organizationSlug: b.slug })).body.id, a.id)
assert.equal(await active(), a.id)
assert.equal((await call(select, { organizationSlug: b.slug })).body.id, b.id)
const cleared = await call(select, { organizationId: null, organizationSlug: a.slug })
assert.equal(cleared.body, null)
assert.equal(cleared.sessionCookie, true)
assert.equal(await active(), null)
assert.equal((await call(select, {})).body, null)
const repeat = await call(select, { organizationId: null })
assert.equal(repeat.body, null)
assert.equal(repeat.sessionCookie, false)
assert.equal((await call('organization/list')).body.length, 2)
assert.equal((await call(select, { organizationId: a.id })).body.id, a.id)
const foreign = await call(select, { organizationId: randomUUIDv7(), organizationSlug: b.slug }, 403)
assert.equal(foreign.body.code, 'USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION')
assert.equal(await active(), null)
assert.equal((await call(select, { organizationId: a.id })).body.id, a.id)
assert.equal((await call('organization/delete', { organizationId: a.id })).body.id, a.id)
assert.equal(await active(), null)
assert.deepEqual((await call('organization/list')).body.map(org => org.id), [b.id])
assert.equal((await call(select, { organizationId: b.id })).body.id, b.id)
console.log('1.7.32 current selection, ID precedence, null, reselection and post-delete organization list')
