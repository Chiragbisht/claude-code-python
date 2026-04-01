#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
TARGET_DIR="${HOME}/.local/bin"
TARGET_PATH="${TARGET_DIR}/pyclaude-code"
BINARY_PATH="${REPO_ROOT}/rust/target/debug/claw"

mkdir -p "${TARGET_DIR}"

(
    cd "${REPO_ROOT}"
    cargo build -p rusty-claude-cli --bin claw --manifest-path rust/Cargo.toml
)

cat > "${TARGET_PATH}" <<EOF
#!/usr/bin/env bash
set -euo pipefail
if [ ! -x "${BINARY_PATH}" ]; then
  (
    cd "${REPO_ROOT}"
    cargo build -p rusty-claude-cli --bin claw --manifest-path rust/Cargo.toml
  )
fi
exec "${BINARY_PATH}" "\$@"
EOF

chmod +x "${TARGET_PATH}"

printf 'Installed %s\n' "${TARGET_PATH}"
printf 'Run: pyclaude-code\n'
