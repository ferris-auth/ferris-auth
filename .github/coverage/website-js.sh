#!/usr/bin/env bash
set -euo pipefail
node --test --test-concurrency=1 --experimental-test-coverage \
  --test-coverage-include='docs/website/brand/*.js' \
  --test-coverage-include='docs/website/static/*.js' \
  --test-coverage-include='docs/site/build.mjs' \
  --test-reporter=spec --test-reporter=lcov \
  --test-reporter-destination=stdout \
  --test-reporter-destination="$RUNNER_TEMP/website-js.lcov" \
  docs/website/tests/*.test.mjs
for path in docs/site/build.mjs docs/website/{brand/motion,brand/turn,static/theme,static/ui}.js; do
  grep -Fxq "SF:$path" "$RUNNER_TEMP/website-js.lcov"
done
