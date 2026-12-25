import assert from 'node:assert/strict'
import {test} from 'node:test'
import {compareFields} from './order.mjs'

test('fixture field order is stable across input permutations and code units',()=>{
  const expected=['A','Z','_','a','aA','aa','z']
  for(let offset=0;offset<expected.length;offset++){
    const shifted=[...expected.slice(offset),...expected.slice(0,offset)]
    assert.deepEqual(shifted.reverse().sort(compareFields),expected)
  }
  assert.equal(compareFields('role','role'),0)
})
