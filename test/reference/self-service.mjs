import assert from 'node:assert/strict'
import { auth } from './library.mjs'
import { credentials } from './sample.mjs'
import { origin } from './plugins.mjs'

async function login() {
  const response = await auth.api.signInUsername({
    body: credentials, headers: new Headers({origin}), asResponse:true
  })
  assert.equal(response.status,200)
  const cookie = response.headers.getSetCookie().map(s=>s.split(';')[0]).join('; ')
  return new Headers({origin,cookie})
}

const headers = await login()
const password = credentials.password
assert.equal((await auth.api.verifyPassword({headers,body:{password}})).status,true)
await assert.rejects(auth.api.verifyPassword({headers,body:{password:password+'!'}}))
const list = () => auth.api.listSessions({headers})
const first = (await list())[0].id
await login()
const second = (await list()).find(s=>s.id!==first)
assert.ok(second.token)
for (let i=0; i<2; i++) {
  const reply = await auth.api.revokeSession({headers,body:{token:second.token}})
  assert.equal(reply.status,true)
}
assert.equal((await list()).length,1)
await login()
assert.equal((await auth.api.revokeOtherSessions({headers})).status,true)
assert.deepEqual((await list()).map(s=>s.id),[first])
assert.equal((await auth.api.revokeSessions({headers})).status,true)
await assert.rejects(list())
console.log('Better Auth password verification and session lifecycle passed')
