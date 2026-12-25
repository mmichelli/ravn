#!/usr/bin/env bash
# Pack the built Linux app with its installer.  Leaves target/ravn-linux-x86_64.tar.gz
set -euo pipefail
cd "$(dirname "$0")/../.."
D=target/ravn-linux-x86_64
rm -rf "$D"; mkdir -p "$D"
cp target/release/ravn target/release/ravn-engine target/release/*.so LICENSE THIRD-PARTY.md packaging/no.michelli.Ravn.svg "$D/"
cp packaging/linux/no.michelli.Ravn.* packaging/linux/install.sh packaging/linux/uninstall.sh "$D/"
tar -C target -czf target/ravn-linux-x86_64.tar.gz ravn-linux-x86_64
echo "Built target/ravn-linux-x86_64.tar.gz"
