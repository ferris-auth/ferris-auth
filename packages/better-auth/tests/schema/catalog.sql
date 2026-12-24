WITH auth AS (
 SELECT name AS t FROM sqlite_schema WHERE type='table'
 AND name IN ('user','session','account','verification','organization','team',
 'teamMember','member','invitation','twoFactor','passkey','apikey')
)
SELECT 'C '||t||'.'||x.name||' '||lower(x.type)||iif(x."notnull",'!','?')||
       ' '||ifnull(x.dflt_value,'-')||' '||x.pk||' '||x.hidden AS line
FROM auth JOIN pragma_table_xinfo(t) x
UNION ALL
SELECT 'F '||t||'.'||f."from"||' '||f."table"||'.'||f."to"||' '||f.seq||
       ' '||f.on_update||' / '||f.on_delete||' / '||f.match
FROM auth JOIN pragma_foreign_key_list(t) f
UNION ALL
SELECT 'I '||t||' '||i.name||' '||i.origin||' '||i."unique"||' '||i.partial||
       ' '||(SELECT group_concat(part,',') FROM
          (SELECT x.name||':'||x.coll||':'||x.desc AS part
           FROM pragma_index_xinfo(i.name) x WHERE x.key=1 ORDER BY x.seqno))
FROM auth JOIN pragma_index_list(t) i
UNION ALL
SELECT 'O '||t||' '||(SELECT group_concat(name,',') FROM
       (SELECT name FROM pragma_table_xinfo(t) ORDER BY cid))
FROM auth
ORDER BY line;
