set -euo pipefail
cd "$(dirname "$0")"
"$1" 'POST /sign-in/username' 'GET /admin/list-users' 'GET /organization/list' \
 'GET /organization/list-teams' 'GET /api-key/list' 'POST /two-factor/enable' \
 'GET /passkey/generate-register-options' | "${NODE:-node}" toggles.mjs
