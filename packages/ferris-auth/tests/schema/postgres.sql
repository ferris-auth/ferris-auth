SELECT t.relname||'.'||a.attname AS field,
 format_type(a.atttypid,a.atttypmod)||CASE WHEN a.attnotnull THEN '!' ELSE '?' END AS storage,
 coalesce(trim(both '''' FROM replace(pg_get_expr(d.adbin,d.adrelid),'::text','')),'-') AS initial,
 CASE WHEN EXISTS (
  SELECT 1 FROM pg_index i WHERE i.indrelid=t.oid AND i.indisprimary
    AND i.indnkeyatts=1 AND i.indkey[0]=a.attnum
 ) THEN 'pk'
 WHEN EXISTS (
  SELECT 1 FROM pg_index i WHERE i.indrelid=t.oid AND i.indisunique
    AND i.indnkeyatts=1 AND i.indpred IS NULL AND i.indisvalid AND (
      i.indkey[0]=a.attnum OR
      (i.indkey[0]=0 AND pg_get_indexdef(i.indexrelid,1,true)
          IN ('lower('||a.attname||' COLLATE "C")','lower(('||a.attname||' COLLATE "C"))'))
    )
 ) THEN 'unique' ELSE '-' END AS identity_key,
 coalesce((
  SELECT r.relname||'.'||c.attname||'.'||
     CASE f.confdeltype WHEN 'c' THEN 'CASCADE' WHEN 'a' THEN 'NO_ACTION' ELSE f.confdeltype::text END
  FROM pg_constraint f JOIN pg_class r ON f.confrelid=r.oid
  JOIN pg_attribute c ON c.attrelid=r.oid AND c.attnum=f.confkey[1]
  WHERE f.contype='f' AND f.conrelid=t.oid AND f.conkey=ARRAY[a.attnum]
 ),'-') AS target
FROM pg_class t JOIN pg_namespace n ON n.oid=t.relnamespace
JOIN pg_attribute a ON a.attrelid=t.oid AND a.attnum>0 AND NOT a.attisdropped
LEFT JOIN pg_attrdef d ON d.adrelid=t.oid AND d.adnum=a.attnum
WHERE n.nspname='public' AND t.relkind IN ('r','p')
