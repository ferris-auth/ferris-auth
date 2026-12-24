// Snapshot the SQL and physical catalog produced by Better Auth on SQLite.
import {readFileSync,writeFileSync} from 'node:fs'
import assert from 'node:assert/strict'

export function capture(db){
 const path=name=>new URL(name,import.meta.url)
 const check=(file,value)=>{
   const text=value.join('\n')+'\n'
   if(process.argv[3]==='--write') writeFileSync(path(file),text)
   else assert.equal(readFileSync(path(file),'utf8'),text,file)
 }
 const sql=db.prepare(`SELECT type,tbl_name,sql FROM sqlite_schema
   WHERE sql IS NOT NULL AND name NOT GLOB 'sqlite_*' ORDER BY rowid`).all()
 const tables=sql.filter(r=>r.type==='table')
 assert.equal(tables.length,12)
 const groups={core:[],plugins:[],indexes:[]}
 for(const r of sql){
   const core=['user','session','account','verification'].includes(r.tbl_name)
   const part=r.type==='index'?'indexes':core?'core':'plugins'
   groups[part].push(r.sql+';')
 }
 for(const [part,rows] of Object.entries(groups)) check('../../src/db/native/native-'+part+'.sql',rows)
 const query=readFileSync(path('catalog.sql'),'utf8')
 const lines=db.prepare(query).all().map(r=>r.line)
 assert.equal(lines.filter(l=>l.startsWith('C ')).length,115)
 for(const group of ['C','F','I','O'])
   check('sqlite-'+group+'.txt',lines.filter(l=>l.startsWith(group+' ')))
}
