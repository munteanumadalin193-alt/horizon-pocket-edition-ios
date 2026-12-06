#!/usr/bin/env bash
# Install the same XcodeGen release for the iOS device and Simulator jobs.
set -euo pipefail

version=2.49.0
checksum=ae5598b33a19ad1e23e775d6648f97375c3529c970905f489358a21055b65e53
install_dir=$(mktemp -d "$RUNNER_TEMP/xcodegen.XXXXXX")
archive="$install_dir/xcodegen.zip"

curl --fail --silent --show-error --location --retry 3 \
  "https://github.com/yonaskolb/XcodeGen/releases/download/$version/xcodegen.zip" \
  --output "$archive"
printf '%s  %s\n' "$checksum" "$archive" | shasum -a 256 --check -
unzip -q "$archive" -d "$install_dir"
# Keep the binary beside its share/xcodegen directory so it finds its setting presets.
test -x "$install_dir/xcodegen/bin/xcodegen"
printf '%s\n' "$install_dir/xcodegen/bin" >> "$GITHUB_PATH"
