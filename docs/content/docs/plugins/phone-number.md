# Phone number

**Isolated implementation only.** The builder rejects this factory. The `Phone` module exposes `send` and `verify` for isolated tests. Its request shapes specify phoneNumber for sending and phoneNumber plus code for verification. The wire constants name `/phone-number/send-otp` and `/phone-number/verify`. Neither is mounted by this builder.

The tests cover expiry, replay, invalid inputs, number and peer limits, and rollback when the issuer fails. Real SMS transport, user-session issuance and registration remain disconnected. Do not present phone login to users.

```rust
use better_auth::{Builder, plugins::{phone_number}};
assert!(Builder::default().plugin(phone_number()).is_err());
```

[Native Better Auth 1.7.31 reference](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/plugins/phone-number.mdx)
