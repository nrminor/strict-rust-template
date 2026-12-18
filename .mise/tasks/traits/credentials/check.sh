#!/usr/bin/env bash
#MISE description="Validate the Traits OpenAI and Clef credentials locally without inference"
set -euo pipefail

pnpm exec varlock load --agent
exec mise run review:credentials:check
