#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

cd "${PROJECT_ROOT}"

echo >&2 "This deletes the local Docker containers, network, and PostgreSQL and MQTT volumes."
echo >&2 "The script backs up app logs and PostgreSQL only. MQTT data will be lost."
read -r -p "Type 'delete local instance' to continue: " confirmation

if [[ "${confirmation}" != "delete local instance" ]]; then
    echo >&2 "Canceled."
    exit 1
fi

"${SCRIPT_DIR}/backup_logs.sh"
cargo xtask stack db backup

docker compose down --volumes --remove-orphans
