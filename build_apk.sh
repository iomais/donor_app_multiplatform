#!/bin/bash
cd /tmp/mp || exit 1
export JAVA_HOME=/tmp/dl/jdk-17.0.21.1+2
export PATH="/tmp/dl/jdk-17.0.21.1+2/bin:/tmp/dl/flutter/bin:$HOME/.cargo/bin:$PATH"
export ANDROID_HOME="$HOME/android-sdk"
export ANDROID_SDK_ROOT="$HOME/android-sdk"
flutter build apk --release --target-platform android-arm64
