#!/usr/bin/env bash
# يبني كور الراست (نفس كور سطح المكتب) لكل معماريات الأندرويد
# ويحط الملفات في jniLibs بتاعة تطبيق فلاتر.
set -euo pipefail
cd "$(dirname "$0")/.."
export ANDROID_HOME="${ANDROID_HOME:-$HOME/android-sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/27.0.12077973}"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android >/dev/null
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o android/app/src/main/jniLibs build --release -p donor_ffi

# تأكيد إن اللي اتبني ده فعلاً من الكوميت الحالي
bash "$(dirname "$0")/check_so_fresh.sh"
