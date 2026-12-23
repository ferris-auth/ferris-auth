# Agent Auth

**External follow-on.** This release has no Rust Agent Auth dependency, builder factory, database migration or HTTP handler. Keep it out of the enabled plugin set.

The separate [official Agent Auth package](https://github.com/better-auth/agent-auth) was tested at 0.6.2 with native Better Auth 1.7.31. The delegated flow registers a signed host and agent, requests sponsor approval and checks grants before `/capability/execute`. It adds agentHost, agent, agentCapabilityGrant and approvalRequest.

A sponsor is distinct from the local virtual actor. A future OD implementation must resolve that actor, tenant, current membership, resource, purpose and expiring grant before it reads inventory. A grant cannot authorize a different audience. MCP user delegation and worker enrollment are separate flows.

[Native Better Auth 1.7.31 reference](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/plugins/agent-auth.mdx)
