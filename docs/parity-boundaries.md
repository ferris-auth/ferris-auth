# Parity and integration boundaries

Ferris targets the Better Auth 1.7.32 server contract for each supported
configuration. Direct libSQL, SeaORM libSQL and SeaORM PostgreSQL
should expose the same status codes, fields, cookie behavior and
authorization results for the same configuration. Database column
representations may differ while preserving their logical semantics.

## Consumer integration

The consumer owns which routes to expose, its authorization and
membership rules, and any projection required by an existing client.
When the standalone profile hard-codes a consumer rule that changes
upstream behavior, track the difference as a library gap. Consumer
policies should be explicit configuration or host-supplied behavior.
Check upstream conformance and consumer security in separate tests.

## Known library gaps in the review branch

| Area | Observed gap |
| --- | --- |
| Username and admin | Username login response omits the upstream bearer. Expired-ban cleanup and configurable admin permissions remain narrower. Admin session management and protected-account deletion have separately tested behavior. |
| Organizations and Teams | The standalone session requires an active organization. Upstream accepts a null selection. Organization deletion and team seat removal differ in which session state survives. A default team receives a timestamp for nullable updatedAt. |
| Two-factor and passkeys | Opt-in deferred challenge and discoverable sign-in have scoped comparisons. Optional fields, trust settings and the full WebAuthn request and response contracts require matched fixtures. |
| API keys and JWT | Key cleanup, re-enable behavior and key-backed identity have divergent semantics. JWT lifetime limits and retired-key acceptance require matched configurations. |
| OAuth and MCP | Machine, resource and consent settings include decisions beyond the core routes. Additional grant types, client authentication, claims and metadata must be exercised separately. |
| Last Login Method | Cookie approval and optional database writes have scoped verification. Custom schema field names, response field readback and method coverage remain incomplete. |

Do not count stronger or weaker policy as an exact upstream match.
Record each successful scenario with its fixture, revision and limits.
A supported but disabled plugin or configuration must leave its routes
and storage disabled. Unported options remain explicit gaps.
