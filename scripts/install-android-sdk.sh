#!/bin/sh
# Install Android SDK pieces needed to sideload Nonograms on a Galaxy S25 Ultra.
# NDK r28+ is required: that phone uses 16 KiB memory pages.
set -eu

root="$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)"
# shellcheck disable=SC1091
. "$root/scripts/android-env.sh"

if ! command -v sdkmanager >/dev/null 2>&1; then
  echo "sdkmanager not found. Install: brew install --cask android-commandlinetools" >&2
  exit 1
fi

yes | sdkmanager --licenses >/dev/null
sdkmanager \
  "platform-tools" \
  "platforms;android-35" \
  "build-tools;35.0.0" \
  "ndk;28.2.13676358"

echo "ANDROID_HOME=$ANDROID_HOME"
echo "NDK installed under $ANDROID_HOME/ndk"
