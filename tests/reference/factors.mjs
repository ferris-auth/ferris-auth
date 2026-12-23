import {base32} from '@better-auth/utils/base32'
import {auth,phone,messages} from './library.mjs'
import {credentials} from './sample.mjs'
import {agent,save} from './record.mjs'
import assert from 'node:assert/strict'

const call=agent('sample')
await call('login','sign-in/username',credentials)
const {raw:start}=await call('enable','two-factor/enable',{password:credentials.password})
const encoded=new URL(start.totpURI).searchParams.get('secret')
const secret=Buffer.from(base32.decode(encoded)).toString()
const {code}=await auth.api.generateTOTP({body:{secret}})
await call('enroll','two-factor/verify-totp',{code})
await call('sign-out','sign-out',{})
const redirect=await call('next.login','sign-in/username',credentials)
assert.ok(redirect.raw.twoFactorRedirect)
await call('pending','get-session')
await call('backup','two-factor/verify-backup-code',{code:start.backupCodes[0]})
await call('restored','get-session')
const sms=agent('bob')
await sms('send','phone-number/send-otp',{phoneNumber:phone})
assert.equal(messages.length,1)
await sms('verify','phone-number/verify',{phoneNumber:phone,code:messages[0].code})
await sms('signed-in','get-session')
save('factors')
