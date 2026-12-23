import {keyMetadata} from "./metadata.mjs"
import { createInterface } from 'node:readline'
import { action } from './sample.mjs'
import { client } from './wire.mjs'
import { auth } from './library.mjs'
const call=client(keyMetadata())
const paths=new Set(Object.values(auth.api).filter(e=>e.path).map(e=>'/api/auth'+e.path))
async function dispatch(q){
  if(q.action)return action(q.action)
  if(!['GET','POST'].includes(q.method)||!paths.has(q.path?.split('?')[0]))return {unsupported:true}
  return (await call(q)).result
}
for await (const line of createInterface({input:process.stdin})){
  try{console.log(JSON.stringify(await dispatch(JSON.parse(line))))}
  catch{console.log('{"unsupported":true}')}
}
