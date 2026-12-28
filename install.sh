#!/usr/bin/env bash
# PlayVice, the launcher for CNF larp, on this PC in one go (Linux): see launcher/install.sh.
exec "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/launcher/install.sh" "$@"
