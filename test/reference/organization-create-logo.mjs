import assert from 'node:assert/strict'
import { betterAuth } from 'better-auth'
import { organization } from 'better-auth/plugins'
import { options, password } from './library.mjs'
import { origin } from './plugins.mjs'

const app = betterAuth({
  ...options,
  plugins: options.plugins.map(plugin => plugin.id === 'organization'
    ? organization({ teams: { enabled: true } })
    : plugin)
})
const post = (route, input, cookie = '') => app.handler(new Request(origin + '/api/auth/' + route, {
  method: 'POST',
  headers: { origin, 'content-type': 'application/json', cookie },
  body: JSON.stringify(input)
}))
const login = await post('sign-in/username', { username: 'chief', password })
assert.equal(login.status, 200)
const cookie = login.headers.getSetCookie().find(c => c.startsWith('__Secure-fixture.session_token='))
assert.ok(cookie)
const reply = await post('organization/create',
  { name: 'Example', slug: 'sample', metadata: { tier: 'one' } }, cookie.split(';')[0])
assert.equal(reply.status, 200)
const body = await reply.json()
assert.equal(body.name, 'Example')
assert.equal(body.slug, 'sample')
assert.deepEqual(body.metadata, { tier: 'one' })
assert.equal(body.members[0].role, 'owner')
assert.ok(Object.hasOwn(body, 'logo'))
assert.equal(body.logo, null)
console.log('1.7.32 metadata-only create returns a null logo')
