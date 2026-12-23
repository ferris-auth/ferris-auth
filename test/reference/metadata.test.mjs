import test from 'node:test'
import assert from 'node:assert/strict'
import {keyMetadata} from './metadata.mjs'

test('reject mismatched metadata before masking', () => {
  const check = keyMetadata()
  const row = {id:'a',start:'abcdef',prefix:null}
  const create = {...row,key:'abcdef'+'0'.repeat(58)}
  const issue = data => check('/api/auth/api-key/create', data)
  const list = data => check('/api/auth/api-key/list?configId=user', {apiKeys:[data]})
  assert.throws(()=>issue({...create,start:'xxxxxx'}))
  assert.throws(()=>issue({...create,prefix:'unexpected'}))
  assert.throws(()=>issue({...create,key:'abcdef'}))
  issue(create)
  list(row)
  assert.throws(()=>list(create))
  assert.throws(()=>list({...row,start:'xxxxxx'}))
  assert.throws(()=>list({...row,id:'b'}))
})
