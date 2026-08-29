#!/bin/sh
set -eu

tool_root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
build_root="$tool_root/.build"
vendor_root="$build_root/vendor"
realm_version="20.0.5"
realm_sha256="c349b1bbd30211da4c00f59dd5e8c60ab0b8e1fdb3599bfd80e7e2185c94ab0b"
realm_archive="$vendor_root/realm-$realm_version.zip"
realm_xcframework="$vendor_root/Realm.xcframework"
realm_framework_dir="$realm_xcframework/macos-arm64_x86_64"
realm_framework="$realm_framework_dir/Realm.framework"

mkdir -p "$vendor_root"

if [ ! -f "$realm_archive" ]; then
  curl --fail --location \
    "https://github.com/realm/realm-swift/releases/download/v$realm_version/Carthage.xcframework.zip" \
    --output "$realm_archive"
fi

actual_sha256=$(shasum -a 256 "$realm_archive" | awk '{print $1}')
if [ "$actual_sha256" != "$realm_sha256" ]; then
  echo "Realm archive checksum mismatch" >&2
  exit 1
fi

if [ ! -d "$realm_xcframework" ]; then
  unzip -q "$realm_archive" -d "$vendor_root"
fi

clang -fobjc-arc \
  "$tool_root/Sources/main.m" \
  "$tool_root/Sources/NeutralExport.m" \
  -o "$build_root/moze-realm-inspector" \
  -F "$realm_framework_dir" \
  -I "$realm_framework/Versions/A/PrivateHeaders" \
  -framework Realm \
  -framework Foundation \
  -Wl,-rpath,"$realm_framework_dir"

echo "$build_root/moze-realm-inspector"
