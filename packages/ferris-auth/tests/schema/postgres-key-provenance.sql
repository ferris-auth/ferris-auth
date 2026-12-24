SELECT 'S '||CASE c.relkind WHEN 'r' THEN 'table' WHEN 'i' THEN 'index' END||' '||c.relname AS line
FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
WHERE n.nspname='public' AND (
 (c.relkind='r' AND c.relname='key_manual_disable')
 OR (c.relkind='i' AND EXISTS (
  SELECT 1 FROM pg_index i JOIN pg_class t ON t.oid=i.indrelid
  WHERE i.indexrelid=c.oid AND t.relname='key_manual_disable'
 ))
)
UNION ALL
SELECT 'S trigger '||h.tgname||' '||c.relname
FROM pg_trigger h JOIN pg_class c ON c.oid=h.tgrelid
JOIN pg_namespace n ON n.oid=c.relnamespace
WHERE n.nspname='public' AND NOT h.tgisinternal AND strpos(h.tgname::text,'key_manual_disable_')=1
UNION ALL
SELECT 'S function '||f.proname
FROM pg_proc f JOIN pg_namespace n ON n.oid=f.pronamespace
WHERE n.nspname='public' AND f.proname='auth_clear_manual_key_disable'
ORDER BY line;
