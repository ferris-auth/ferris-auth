import { auth } from './library.mjs'
import { origin } from './plugins.mjs'

const confidential=/^(token|access_token|refresh_token|id_token|code_verifier|code_challenge|privateKey|publicKey|key|start|prefix|secret|challenge|totpURI|clientSecret|password|authorizationCodeId|signature|attestationObject|clientDataJSON|authenticatorData|rawId|credentialID|userHandle)$/i

export function clean(value,key=''){
  if(value===null||value===undefined)return value
  if(key==='backupCodes'&&Array.isArray(value))return value.map(()=>'<redacted>')
  if(key==='url'&&typeof value==='string')return value.split('?')[0]
  if(typeof value==='string'&&confidential.test(key))return '<redacted>'
  if(Array.isArray(value))return value.map(v=>clean(v))
  if(typeof value==='object')return Object.fromEntries(
    Object.entries(value).map(([k,v])=>[k,clean(v,k)]))
  return value
}

export function client(check){
  const jar=new Map()
  return async function call({path,method,body,cookie,origin:from=origin}){
    const headers=new Headers()
    if(from!==null)headers.set('Origin',from)
    const sent=cookie??[...jar.values()].join('; ')
    if(sent)headers.set('Cookie',sent)
    const form=body instanceof URLSearchParams
    if(body!==undefined)headers.set('Content-Type',form?'application/x-www-form-urlencoded':'application/json')
    const url=new URL(path,origin)
    if(url.origin!==origin)throw Error('Unexpected origin')
    const response=await auth.handler(new Request(url,{headers,method,
      body:form?body:JSON.stringify(body)}))
    const cookies=[]
    let cookieSet=false,cookieCleared=false
    for(const raw of response.headers.getSetCookie()){
      const [pair,...attrs]=raw.split(/; */)
      const [name,value]=pair.split('=')
      const clear=!value||attrs.some(a=>/^max-age=0$/i.test(a))
      if(clear)jar.delete(name)
      else jar.set(name,pair)
      if(name.endsWith('.session_token')){
        if(clear)cookieCleared=true
        else cookieSet=true
      }
      const attributes=attrs.map(a=>a.replace(/^Expires=.*/i,'Expires=<date>'))
      const hint=name.endsWith('last_used_login_method')?value:undefined
      cookies.push({name,clear,attributes,hint})
    }
    const text=await response.text()
    const data=text&&response.headers.get('content-type')?.includes('json')?JSON.parse(text):null
    const location=response.headers.get('location')
    if (response.status === 200) check?.(path, data)
    const result={status:response.status,body:clean(data),cookieSet,cookieCleared}
    return {result,raw:data,location,cookies}
  }
}
