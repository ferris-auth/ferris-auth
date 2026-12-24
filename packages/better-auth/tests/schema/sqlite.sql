SELECT t.name||'.'||x.name AS field,
 lower(x.type)||CASE x."notnull" WHEN 1 THEN '!' ELSE '?' END AS storage,
 COALESCE(trim(x.dflt_value,''''),'-') AS initial,
 CASE WHEN x.pk THEN 'pk'
 WHEN EXISTS (
  SELECT 1 FROM pragma_index_list(t.name) i
  WHERE i."unique"=1 AND i.partial=0
  AND (SELECT count(*) FROM pragma_index_info(i.name))=1
  AND (SELECT name FROM pragma_index_info(i.name))=x.name
 ) THEN 'unique' ELSE '-' END AS identity_key,
 COALESCE((
  SELECT fk."table"||'.'||fk."to"||'.'||replace(fk.on_delete,' ','_')
  FROM pragma_foreign_key_list(t.name) fk WHERE fk."from"=x.name
 ),'-') AS target
FROM sqlite_master t JOIN pragma_table_xinfo(t.name) x
WHERE t.type='table' AND t.name NOT GLOB 'sqlite_*'
