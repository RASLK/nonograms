# Source before SDK/NDK commands: `source scripts/android-env.sh`
# Reference device: Samsung Galaxy S25 Ultra (arm64, 16 KiB pages).

export JAVA_HOME="${JAVA_HOME:-/opt/homebrew/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home}"
export ANDROID_HOME="${ANDROID_HOME:-/opt/homebrew/share/android-commandlinetools}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"

ndk_dir="$(ls -d "${ANDROID_HOME}/ndk"/* 2>/dev/null | sort | tail -n 1 || true)"
if [ -n "${ndk_dir}" ]; then
  export ANDROID_NDK_ROOT="${ndk_dir}"
  export ANDROID_NDK_HOME="${ndk_dir}"
fi

export PATH="${HOME}/.rustup/toolchains/stable-aarch64-apple-darwin/bin:${HOME}/.cargo/bin:${JAVA_HOME}/bin:${ANDROID_HOME}/cmdline-tools/latest/bin:${ANDROID_HOME}/platform-tools:${PATH}"
