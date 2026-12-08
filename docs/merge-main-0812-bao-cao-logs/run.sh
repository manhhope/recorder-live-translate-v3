#!/bin/zsh
cd /Volumes/Node/rlt-integration-main-0812 || exit 99
export CARGO_TARGET_DIR=/tmp/rlt-target-0812
L=/tmp/rlt0812-logs
(npm ci) > $L/0-npm-ci.log 2>&1; echo "npm ci EXIT=$?" >> $L/0-npm-ci.log
(cargo test --workspace) > $L/1-cargo-test.log 2>&1; echo "EXIT=$?" >> $L/1-cargo-test.log
(cargo clippy --workspace --all-targets -- -D warnings) > $L/2-clippy.log 2>&1; echo "EXIT=$?" >> $L/2-clippy.log
(npm run test:unit) > $L/3-unit.log 2>&1; echo "EXIT=$?" >> $L/3-unit.log
(npm run test:i18n) > $L/4-i18n.log 2>&1; echo "EXIT=$?" >> $L/4-i18n.log
(RLT_E2E_PORT=4392 npx playwright test) > $L/5-playwright.log 2>&1; echo "EXIT=$?" >> $L/5-playwright.log
echo ALLDONE > $L/done
