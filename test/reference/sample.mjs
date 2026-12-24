import {company,db,ids} from './library.mjs'
import { hashPassword } from 'better-auth/crypto'
import { randomBytes } from 'node:crypto'

export const credentials={username:'sample',password:process.env.FERRIS_TEST_PASSWORD ?? randomBytes(24).toString('base64url')}
company()
db.prepare('UPDATE organization SET name=?,slug=? WHERE id=?').run('Home','home',ids.org)
db.prepare('UPDATE user SET username=?,displayUsername=?,name=?,email=? WHERE id=?')
  .run('sample','sample','Sample','sample@example.invalid',ids.alice)
db.prepare('UPDATE account SET password=? WHERE userId=?')
  .run(await hashPassword(credentials.password),ids.alice)
export function action(name){
  const statements=new Map([
    ['ban','UPDATE user SET banned=1 WHERE id=?'],
    ['leave','DELETE FROM member WHERE userId=?'],
    ['revoke','DELETE FROM session WHERE userId=?']
  ])
  if(!statements.has(name))return {unsupported:true}
  const changes=db.prepare(statements.get(name)).run(ids.alice).changes
  return {ok:changes>0}
}
