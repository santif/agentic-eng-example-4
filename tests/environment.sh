#!/usr/bin/env bash
# Exercise exactly the same export rules as the runtime launcher without printing secrets.
set -euo pipefail
scope() (
  local role=$1 variable
  source infra/env.sh
  shift
  for variable in ADMIN_SECRET PG_SECRET IDP_SECRET DEMO_SECRET TEST_SECRET SALES_SECRET FULFILLMENT_SECRET WEB_SECRET CACHE_SECRET "$@"; do
    if printenv "$variable" >/dev/null; then
      echo "Unexpected credential $variable in $role" >&2
      exit 1
    fi
  done
)
scope edge REVERB_SECRET REVERB_APP_SECRET SALES_DB FULFILLMENT_DB DATABASE_URL APP_KEY REDIS_URL CLIENT_SECRET BROKER_SECRET
scope reverb:start SALES_DB FULFILLMENT_DB DATABASE_URL CLIENT_SECRET BROKER_SECRET
scope queue:work FULFILLMENT_DB BROKER_SECRET
scope sales:expire-proposals FULFILLMENT_DB CLIENT_SECRET BROKER_SECRET
scope delivery:work CLIENT_SECRET
scope serve BROKER_SECRET
scope schedule:run
for role in web scheduler worker queue; do
  pid=$(cat ".local/$role.pid")
  [[ $(readlink "/proc/$pid/exe") == "$PWD/target/runtime/app" ]]
done
echo "Process credential scopes and stable executable paths passed"
