"""Source boundary for the two query compilers. Run via test/layout.py."""
from pathlib import Path
import re

src = Path("packages")
raw = re.compile(r'\b(?:SELECT\s+|INSERT\s+INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM|REPLACE\s+INTO)', re.I)
unbound = re.compile(r'\.(?:query|execute|prepare|execute_batch)\s*\(\s*(?:[r#]*"|&?format!|&?sql\b)')
for path in src.glob("*/src/**/*.rs"):
    sub = path.relative_to(src).as_posix()
    if "tests" in path.parts or path.name == "tests.rs":
        continue
    if sub == "sea-orm-adapter/src/binary.rs":
        continue
    if sub.startswith(("api-key/src/direct", "ferris-auth/src/adapters/direct")):
        continue
    text = re.sub(r"(?m)^\s*//.*$", "", path.read_text())
    if sub == "ferris-auth/src/db/mod.rs":
        catalog = '"SELECT 1 FROM sqlite_schema WHERE name NOT GLOB \'sqlite_*\' LIMIT 1"'
        assert text.count(catalog) == 1
        text = text.replace(catalog, "catalog")
        text = text.replace('"CREATE TABLE auth_schema(version TEXT PRIMARY KEY NOT NULL)"', "ddl")
    if sub == "ferris-auth/src/db/plan.rs":
        text = text.replace("CREATE VIEW auth_user AS SELECT ", "")
    assert not raw.search(text), f"SQL outside compiler in {sub}"
    if sub not in {"ferris-auth/src/adapters/run.rs", "api-key/src/store.rs",
                   "sea-orm-adapter/src/host.rs"}:
        assert not unbound.search(text), f"direct execution in {sub}"
    if sub.startswith("sea-orm-adapter/src/"):
        assert not re.search(r"Expr::cust|Statement::from_sql|direct::build", text), sub

adapter = (src/"ferris-auth/src/adapters/mod.rs").read_text()
assert "Self::SeaOrm(a) => a.libsql(op)," in adapter
assert adapter.count("direct::build(") == 1
routes = (src/"ferris-auth/src/api/mod.rs").read_text()
assert "auth_api_key::call_with(" in routes and ".call_with(adapter," in routes
print("Storage routing guard passed")
