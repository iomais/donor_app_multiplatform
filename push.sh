#!/bin/bash
cd /tmp/mp || exit 1
git add -A
git -c user.name="iomais" -c user.email="iomais@users.noreply.github.com" commit -q -m "الإصدار 1.0.43+44: إعدادات المستخدم بتوصل لكور الراست، «يوم الميلاد» ملاحظة، والتشكيل بيرجع للأسماء"
TOK=$(cat ~/.ghpat)
git -c http.extraheader="Authorization: Basic $(printf 'x-access-token:%s' "$TOK" | base64 -w0)" push origin main 2>&1 | tail -2
git log --oneline -1
