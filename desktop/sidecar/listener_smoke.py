#!/usr/bin/env python3
"""تجربة المستمع: بيشغّل الملف التنفيذي ويستنى كود الربط (QR).

الاستخدام: python3 listener_smoke.py ./dist/donor_listener
بيرجّع 0 لو المستمع قام وطلع QR، وغير كده 1 مع سبب الفشل.

مش محتاج واتس اب ولا موبايل: كود الربط بييجي من سيرفرات واتس اب بمجرد ما
الاتصال يقوم، فالتجربة دي بتثبت إن الملف بيشتغل فعلًا.
"""
import json
import os
import select
import subprocess
import sys
import tempfile
import time

TIMEOUT = int(os.environ.get("LISTENER_SMOKE_TIMEOUT", "90"))


def main():
    if len(sys.argv) < 2:
        print("usage: listener_smoke.py <listener-binary> [session.sqlite3]")
        return 2
    binary = sys.argv[1]
    session = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
        tempfile.mkdtemp(prefix="wa-smoke-"), "session.sqlite3"
    )
    err = tempfile.NamedTemporaryFile(prefix="wa-smoke-", suffix=".log", delete=False)
    p = subprocess.Popen(
        [binary, session],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=err,
        text=True,
        bufsize=1,
    )
    events = []
    qr = False
    error = ""
    deadline = time.time() + TIMEOUT
    try:
        while time.time() < deadline:
            ready, _, _ = select.select([p.stdout], [], [], 2)
            if not ready:
                if p.poll() is not None:
                    break
                continue
            line = p.stdout.readline()
            if not line:
                break
            try:
                ev = json.loads(line)
            except Exception:
                continue
            name = ev.get("ev", "")
            events.append(name)
            print("event:", line.strip()[:200])
            if name == "qr":
                qr = True
                break
            if name == "error":
                error = ev.get("message", "")
                break
    finally:
        try:
            p.kill()
            p.wait(timeout=10)
        except Exception:
            pass

    print("events:", events)
    if qr:
        print("OK: المستمع قام ووصل لكود الربط")
        return 0
    if error:
        print("FAIL: المستمع طلع خطأ:", error)
    elif p.returncode not in (0, None, -9):
        print("FAIL: المستمع وقف بكود", p.returncode)
    else:
        print("FAIL: مفيش QR خلال %s ثانية" % TIMEOUT)
    try:
        tail = open(err.name, encoding="utf-8", errors="replace").read()[-3000:]
        if tail.strip():
            print("--- stderr ---")
            print(tail)
    except Exception:
        pass
    return 1


if __name__ == "__main__":
    sys.exit(main())
