#!/bin/bash
set -e

echo "Installing Marvel Character Management Application..."

# Build release binaries
cargo build --release -p marvel-api

# Copy binaries
cp target/release/marvel-api /usr/local/bin/

# Create config directory
mkdir -p /opt/marvel/config
cp config/default.toml /opt/marvel/config/
cp config/production.toml /opt/marvel/config/

# Create systemd service
cp installer/systemd/marvel-api.service /etc/systemd/system/
systemctl daemon-reload

echo "Installation complete!"
echo "Configure your environment variables in /opt/marvel/config/"
echo "Start the service with: systemctl start marvel-api"
