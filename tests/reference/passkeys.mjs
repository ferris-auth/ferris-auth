import { createRequire } from 'node:module'
import assert from 'node:assert/strict'
import {origin} from './plugins.mjs'
import {credentials} from './sample.mjs'
import {agent,save,rows} from './record.mjs'
const {chromium}=createRequire(import.meta.url)('playwright-core')
const call=agent('sample')
const browser=await chromium.launch({executablePath:'/usr/bin/google-chrome',
  args:['--no-proxy-server','--disable-background-networking','--disable-gpu',
    '--host-resolver-rules=MAP * ~NOTFOUND']})
try{
  const context=await browser.newContext({serviceWorkers:'block'})
  await context.route('**/*',route=>route.request().url()===origin+'/'?
    route.fulfill({contentType:'text/html',body:'<title>Offline fixture</title>'}):route.abort())
  const page=await context.newPage()
  const cdp=await context.newCDPSession(page)
  await cdp.send('WebAuthn.enable')
  await cdp.send('WebAuthn.addVirtualAuthenticator',{options:{
    protocol:'ctap2',transport:'internal',hasResidentKey:true,hasUserVerification:true,
    isUserVerified:true,automaticPresenceSimulation:true
  }})
  await page.goto(origin+'/')
  await call('login','sign-in/username',credentials)
  for(const register of [true,false]){
    const mode=register?'register':'authenticate'
    const {raw}=await call(mode+'.options','passkey/generate-'+mode+'-options')
    const response=await page.evaluate(async({register,raw})=>{
      const credential=register?
        await navigator.credentials.create({publicKey:PublicKeyCredential.parseCreationOptionsFromJSON(raw)}):
        await navigator.credentials.get({publicKey:PublicKeyCredential.parseRequestOptionsFromJSON(raw)})
      return credential.toJSON()
    },{register,raw})
    const route=register?'verify-registration':'verify-authentication'
    const res=await call(mode+'.verify','passkey/'+route,{response})
    assert.equal(res.status,200)
    if(register){
      await call('registered','passkey/list-user-passkeys')
      await call('logout','sign-out',{})
    }
  }
  await call('session','get-session')
  save('passkeys')
}finally{await browser.close()}
