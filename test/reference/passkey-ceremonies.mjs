// Invoked over private pipes by the Rust upstream test. All data is synthetic.
import {compareFields} from './order.mjs'
import { createInterface } from 'node:readline'
import assert from 'node:assert/strict'
import { verifyAuthenticationResponse } from '@simplewebauthn/server'
import { origin } from './plugins.mjs'
import { client } from './wire.mjs'
import { db, password } from './library.mjs'

const lines = createInterface({input:process.stdin})[Symbol.asyncIterator]()
const read = async () => JSON.parse((await lines.next()).value)
const send = data => process.stdout.write(JSON.stringify(data)+'\n')
const alice = client(), guest = client()
const call = async (client, path, body, status=200) => {
  const res = await client({path:'/api/auth/passkey/'+path,method:body?'POST':'GET',body})
  assert.equal(res.result.status,status,path)
  return res.raw
}
const register = 'generate-register-options'
const auth = 'generate-authenticate-options'
const verify = 'verify-registration'
const login = 'verify-authentication'
await call(guest,register,undefined,401)
const start = await alice({path:'/api/auth/sign-in/username',method:'POST',body:{username:'alice',password}})
assert.equal(start.result.status,200)
const query = '?authenticatorAttachment=cross-platform&name=My%20key&context=abc'
const create = await call(alice,register+query)
send(create)
const proof = await read()
const key = await call(alice,verify,proof)
assert.equal(key.credentialID,proof.response.id)
assert.equal(key.userId,start.raw.user.id)
assert.equal((await call(alice,verify,proof,400)).code,'CHALLENGE_NOT_FOUND')
const exclude = (await call(alice,register)).excludeCredentials
const allow = (await call(alice,auth)).allowCredentials
assert.deepEqual(exclude,allow)
assert.equal(allow[0].id,key.credentialID)
const opts = await call(guest,auth)
assert.equal(opts.allowCredentials,undefined)
send({opts,allow,name:key.name,deviceType:key.deviceType,backedUp:key.backedUp,
  transports:key.transports,aaguid:key.aaguid,fields:Object.keys(key).sort(compareFields)})
const signed = await read()
const result = await call(guest,login,signed)
assert.equal(result.session.userId,key.userId)
assert.equal(result.user.id,key.userId)
assert.equal((await call(guest,login,signed,400)).code,'CHALLENGE_NOT_FOUND')
assert.ok(db.prepare('SELECT counter FROM passkey').get().counter>key.counter)
assert.equal((await guest({path:'/api/auth/get-session',method:'GET'})).raw.session.id,result.session.id)
// Cross-check Ferris's wire key using the verifier shipped with the pinned JS fixture.
const {item,challenge,response} = await read()
const {verified} = await verifyAuthenticationResponse({
  response, expectedChallenge:challenge, expectedOrigin:origin,
  expectedRPID:new URL(origin).hostname, requireUserVerification:true,
  credential:{id:item.credentialID,publicKey:Buffer.from(item.publicKey,'base64'),counter:item.counter}
})
assert.ok(verified)
send({result:Object.keys(result).sort(compareFields),verified})
