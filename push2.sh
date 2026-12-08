#!/bin/bash
cd /tmp/mp || exit 1
sed -i 's/"version": "0.1.5"/"version": "0.1.6"/' desktop/src-tauri/tauri.conf.json
sed -i 's/^version = "0.1.5"$/version = "0.1.6"/' desktop/src-tauri/Cargo.toml
grep -n '0.1.6' desktop/src-tauri/tauri.conf.json desktop/src-tauri/Cargo.toml | head -4
git add -A
git -c user.name="iomais" -c user.email="iomais@users.noreply.github.com" commit -q -m "سطح المكتب 0.1.6: التحليل بياخد إعدادات المستخدم من lists.json زي الأندرويد"
TOK=$(cat ~/.ghpat)
git -c http.extraheader="Authorization: Basic $(printf 'x-access-token:%s' "$TOK" | base64 -w0)" push origin main 2>&1 | tail -2
git log --oneline -1
