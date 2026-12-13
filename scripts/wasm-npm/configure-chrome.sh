#!/usr/bin/env bash
set -euo pipefail

if [[ "$RUNNER_ENVIRONMENT" == self-hosted ]]; then
    # Isolated runner pods cannot run Chrome's nested sandbox.
    wrapper="$RUNNER_TEMP/chrome-ci"
    printf '#!/bin/bash\nexec %q --no-sandbox "$@"\n' "$CHROME_PATH" > "$wrapper"
    chmod +x "$wrapper"
    echo "CHROME_BIN=$wrapper" >> "$GITHUB_ENV"
else
    # Ubuntu 24.04 restricts the user namespaces Chrome's sandbox needs.
    sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0
    echo "CHROME_BIN=$CHROME_PATH" >> "$GITHUB_ENV"
fi
