#!/bin/bash
cd /tmp/mp/build/app/outputs/flutter-apk || exit 1
npx -y @file-kiwi/node --title "Donors 1.0.43" /tmp/mp/build/app/outputs/flutter-apk/app-release.apk
