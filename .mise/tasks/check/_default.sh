#!/usr/bin/env bash
#MISE description="Run offline checks, then review changed files with Traits"
set -euo pipefail

mise run check:offline
exec mise run review:traits -- "$@"
