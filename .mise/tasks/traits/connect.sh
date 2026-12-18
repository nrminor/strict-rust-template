#!/usr/bin/env bash
#MISE description="Connect Traits to this repository in the running OpenCode service without writing a config file"
set -euo pipefail

location=$(node -p 'encodeURIComponent(process.cwd())')
exec opencode api put "/api/experimental/mcp/traits?location%5Bdirectory%5D=$location" \
  --data '{"config":{"type":"local","command":["mise","run","--raw","--quiet","traits:mcp"]}}'
