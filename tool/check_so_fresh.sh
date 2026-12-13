#!/usr/bin/env bash
# ============================================================
# حارس: بيمنع إن مكتبة الأندرويد القديمة تتشحن.
# كل .so بيتبني من الكور بيبقى جواه بصمة الكوميت (ffi/build.rs)،
# والفحص ده بيقارنها بـ HEAD. لو مش مطابقة، البناء بيفشل.
# الاستخدام: bash tool/check_so_fresh.sh
# ============================================================
set -euo pipefail
cd "$(dirname "$0")/.."

head=$(git rev-parse HEAD)
want="donor-core@$head"
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  want="donor-core@$head-dirty"
  echo "⚠️ فيه تعديلات مش متكومتة — البصمة المطلوبة $want" >&2
fi

fail=0
shopt -s nullglob
libs=(android/app/src/main/jniLibs/*/libdonor_ffi.so)
if [ ${#libs[@]} -eq 0 ]; then
  echo "❌ مفيش مكتبات في android/app/src/main/jniLibs — شغّل tool/build_rust_android.sh" >&2
  exit 1
fi

for so in "${libs[@]}"; do
  if grep -aqF -- "$want" "$so"; then
    echo "✅ $so مطابق ($want)"
  else
    got=$(grep -aoE 'donor-core@[0-9a-f]{40}(-dirty)?' "$so" | sort -u | head -1)
    echo "❌ $so مش مطابق للكور: متوقع $want، اللي في الملف: ${got:-مفيش بصمة}" >&2
    fail=1
  fi
done
exit $fail
