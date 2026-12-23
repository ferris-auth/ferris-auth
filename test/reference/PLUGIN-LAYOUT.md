# Upstream 1.7.31 package boundaries

Use one Git repository with a Cargo workspace. All six installed package
manifests point at github.com/better-auth/better-auth. See surface.json
for their exact repository directories, factory order, plugin IDs, schema
contributions, hook counts, error symbols and endpoint method/path pairs.

| Upstream | Proposed Rust boundary |
| --- | --- |
| @better-auth/core | Core traits, context, adapters and plugin contracts |
| better-auth | Main library, HTTP handler and core auth API |
| better-auth/plugins | Main library modules username, phoneNumber, admin, organization, twoFactor, jwt, lastLoginMethod |
| @better-auth/passkey | Separate passkey crate |
| @better-auth/api-key | Separate API key crate |
| @better-auth/oauth-provider | Separate OAuth provider crate |
| @better-auth/mcp | Separate MCP crate wrapping the OAuth provider |

Expose ordered plugin registration in the main builder. Compiling a crate
makes its factory available. Only registering it activates the endpoints,
schema and hooks. Preserve each factory's exact wire names and order.
Teams is organization({teams:{enabled:true}}). The dual user/organization
key configurations belong to one apiKey instance. mcp returns a decorated
oauth-provider plugin. Register it once. lastLoginMethod uses cookies here.
Do not turn verifyApiKey or other pathless APIs into public routes.

The existing extensions crate spans several boundaries. It can remain a
temporary facade while porting. Scope app-specific gates outside these
packages. This reference describes the target and does not edit the Rust repo.
