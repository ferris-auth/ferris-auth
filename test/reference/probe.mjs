import {auth,db,versions,enabled} from './library.mjs'
console.log(versions,enabled.map(p=>p.id))
for(const [name,e] of Object.entries(auth.api)){
 if(/team|permission|key|organization|member|username/i.test(name)) console.log(name,e.path)
}
console.log(db.prepare("select name from sqlite_schema where type='table'").all().map(r=>r.name))
