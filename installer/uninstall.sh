#!/bin/bash
set -e

echo "Uninstalling Marvel Character Management Application..."

systemctl stop marvel-api 2>/dev/null || true
systemctl disable marvel-api 2>/dev/null || true
rm -f /etc/systemd/system/marvel-api.service
systemctl daemon-reload

rm -f /usr/local/bin/marvel-api
rm -rf /opt/marvel

echo "Uninstallation complete!"
