WITH private AS (
 SELECT name AS t FROM sqlite_schema WHERE type='table' AND name='key_manual_disable'
)
SELECT 'C '||t||'.'||x.name||' '||lower(x.type)||iif(x."notnull",'!','?')||
       ' '||ifnull(x.dflt_value,'-')||' '||x.pk||' '||x.hidden AS line
FROM private JOIN pragma_table_xinfo(t) x
UNION ALL
SELECT 'F '||t||'.'||f."from"||' '||f."table"||'.'||f."to"||' '||f.seq||
       ' '||f.on_update||' / '||f.on_delete||' / '||f.match
FROM private JOIN pragma_foreign_key_list(t) f
UNION ALL
SELECT 'I '||t||' '||i.name||' '||i.origin||' '||i."unique"||' '||i.partial||
       ' '||(SELECT group_concat(part,',') FROM
          (SELECT x.name||':'||x.coll||':'||x.desc AS part
           FROM pragma_index_xinfo(i.name) x WHERE x.key=1 ORDER BY x.seqno))
FROM private JOIN pragma_index_list(t) i
UNION ALL
SELECT 'S '||type||' '||name||' '||tbl_name||' '||replace(sql,char(10),' ')
FROM sqlite_schema
WHERE (type='table' AND name='key_manual_disable')
 OR (type='trigger' AND (name GLOB 'key_manual_disable_*' OR instr(sql,'key_manual_disable')>0))
ORDER BY line;
