# SeaORM follow-up

The expanded [adapter](docs/content/docs/adapters/sea-orm.md) covers runtime operations for the supported identity and plugin flows. It preserves the direct libSQL default. Tests exercise both paths, including bootstrap, quota rejection, rollback, binary parameters, TOTP, WebAuthn, Teams and the isolated phone service. The feature run passed 56 tests and the default run passed 54.

The native executor accepts caller-owned PostgreSQL connections and transactions. This patch still requires libSQL for the Axum router. PostgreSQL installation and full router support require separate integration. MySQL and MariaDB are deferred.

# 1.7.32 reference update

[Scope, evidence and limitations](docs/v1.7.32.md). The default and SeaORM feature runs each passed 43 tests. The native reference checked quota rejection, TOTP issuer, username and phone hints and empty deletion. Six comparison harness tests and 34 release tests passed. The 42-step comparison remains intentionally nonzero. The Rust profile denies sessions after membership loss or a ban and clears stale cookies.

## Earlier checkpoints

[History through v1.7.31](docs/progress-1.7.31.md)
