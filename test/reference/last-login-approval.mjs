import assert from 'node:assert/strict'
import { DatabaseSync } from 'node:sqlite'
import { betterAuth } from 'better-auth'
import { lastLoginMethod, username } from 'better-auth/plugins'
import { getMigrations } from 'better-auth/db/migration'
import { db, ids, options, password } from './library.mjs'
import { origin } from './plugins.mjs'

for (const decision of ['allow', 'deny', 'throw']) {
  let calls = 0
  const database = new DatabaseSync(':memory:')
  const config = {
    ...options, database,
    plugins: [username(), lastLoginMethod({
      cookieName: '__Host-fixture.last_used_login_method',
      customResolveMethod: () => 'password',
      maxAge: 120,
      async beforeStoreCookie(ctx, method) {
        await Promise.resolve()
        calls++
        assert.equal(ctx.path, '/sign-in/username')
        assert.equal(method, 'password')
        if (decision === 'throw') throw new Error('Synthetic approval failure')
        return decision === 'allow'
      }
    })]
  }
  await (await getMigrations(config)).runMigrations()
  for (const [table, field] of [['user', 'id'], ['account', 'userId']]) {
    const columns = database.prepare('SELECT name FROM pragma_table_info(?)').all(table)
      .map(row => row.name)
    const row = db.prepare('SELECT * FROM "' + table + '" WHERE "' + field + '"=?').get(ids.chief)
    database.prepare('INSERT INTO "' + table + '" (' + columns.map(c => '"' + c + '"').join(',')
      + ') VALUES (' + columns.map(() => '?').join(',') + ')').run(...columns.map(c => row[c]))
  }
  const app = betterAuth(config)
  const login = value => app.handler(new Request(origin + '/api/auth/sign-in/username', {
    method: 'POST', headers: { origin, 'content-type': 'application/json' },
    body: JSON.stringify({ username: 'chief', password: value })
  }))
  const failed = await login('invalid synthetic password')
  assert.equal(failed.status, 401)
  assert.equal(calls, 0)
  const signedIn = await login(password)
  assert.equal(signedIn.status, 200)
  assert.equal(calls, 1)
  const cookies = signedIn.headers.getSetCookie()
  assert.ok(cookies.some(c => c.startsWith('__Secure-fixture.session_token=')))
  const hint = cookies.find(c => c.startsWith('__Host-fixture.last_used_login_method='))
  if (decision === 'allow') {
    assert.ok(hint?.startsWith('__Host-fixture.last_used_login_method=password;'))
    assert.ok(hint.includes('Max-Age=120'))
  } else {
    assert.equal(hint, undefined)
  }
  database.close()
  console.log('1.7.32 async cookie decision:', decision)
}
