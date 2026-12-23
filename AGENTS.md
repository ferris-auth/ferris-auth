# Contributor and agent guidance

Sign all commits. For every new commit subject and every PR, squash or merge
title you control, use scoped Conventional Commits. Follow exactly
`type(scope): summary` with lowercase type and scope and a concise imperative
summary beginning lowercase. Example `docs(contributing): require scoped conventional commits`.
Preserve existing hooks and signed history. Never move released tags.

Keep handwritten source files under 4,000 bytes. Run the optional subject
check with `./hooks/commit-msg <message-file>`. To opt in locally when no
hook or hooks path is already configured, use `git config --local core.hooksPath hooks`.
Otherwise chain the check from your existing hook. Review imperative wording
manually. The hook checks structure only.
