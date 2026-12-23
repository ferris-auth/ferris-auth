import {agent,control,save} from './record.mjs'
import {credentials} from './sample.mjs'
const call=agent('sample')
const login='sign-in/username'
const read='get-session'
await call('empty',read)
await call('unknown',login,{...credentials,username:'unknownfixture'})
await call('wrong',login,{...credentials,password:'wrong-fixture-password'})
await call('required',login,{username:'sample'})
await call('empty-name',login,{...credentials,username:''})
await call('foreign-origin',login,credentials,{origin:'https://untrusted.invalid'})
await call('login',login,credentials)
await call('active',read)
await call('without-cookie',read,undefined,{cookie:''})
await call('logout','sign-out',{})
await call('after-logout',read)
await call('logout-empty','sign-out',{})
for(const name of ['revoke','leave','ban']){
  await call(name+'.login',login,credentials)
  control(name)
  await call(name+'.read',read)
  await call(name+'.logout','sign-out',{})
}
await call('banned-login',login,credentials)
save('core')
