"""مستمع واتس اب: sidecar بيشتغل جوه التطبيق.

بيقرأ أوامر JSON من stdin، وبيكتب أحداث JSON على stdout (سطر لكل حدث):

  {"ev":"qr","png":"<base64 png>","text":"<raw>"}     كود الربط
  {"ev":"pair_code","code":"ABCD-EFGH","phone":"2010..."}  كود الربط بالرقم
  {"ev":"pair_error","message":"..."}               تعذر الربط بالرقم
  {"ev":"status","state":"connecting|connected|logged_out","message":"..."}
  {"ev":"groups","items":[{"id":"...","name":"..."}]}
  {"ev":"msg","time":"...","name":"...","number":"...","text":"...","id":"...","group":"..."}
  {"ev":"delete","id":"..."}                          ردّ نصه «حذف»
  {"ev":"error","message":"..."}
  {"ev":"log","message":"..."}

كل حاجة تانية بتتكتب على stderr عشان ما تبوّظش البروتوكول.
"""
import base64
import io
import json
import os
import sys
import threading
import time
from datetime import datetime

# قناة البروتوكول: نسخة من stdout الأصلي، وبعدها نحوّل stdout نفسه لـ stderr
_proto = os.fdopen(os.dup(1), "w", encoding="utf-8", buffering=1)
try:
    os.dup2(2, 1)
except Exception:
    pass
sys.stdout = sys.stderr

# ---------------------------------------------------------------------------
# تشغيل مستقل (دبل كليك على donor_listener.exe): الكونسول بيعرض كود الربط بس،
# وكل اللوج والرسايل التانية بتتكتب في ملف جنب الملف التنفيذي عشان ماتضيعش.
# ---------------------------------------------------------------------------
def _is_standalone():
    try:
        return bool(sys.stdin) and sys.stdin.isatty()
    except Exception:
        return False


STANDALONE = _is_standalone()
_CONSOLE = None
_LOG_PATH = ""


def _log_path():
    base = (
        os.path.dirname(os.path.abspath(sys.executable))
        if getattr(sys, "frozen", False)
        else os.path.dirname(os.path.abspath(__file__))
    )
    return os.path.join(base, "donor_listener.log")


if STANDALONE:
    try:
        _console_fd = os.dup(2)
        _log_file = open(_log_path(), "a", encoding="utf-8", buffering=1)
        # أي كتابة على fd 2 (حتى من مكتبات C) تروح الملف
        os.dup2(_log_file.fileno(), 2)
        sys.stderr = _log_file
        sys.stdout = _log_file
        _CONSOLE = os.fdopen(_console_fd, "w", encoding="utf-8", buffering=1)
        _LOG_PATH = _log_path()
        # مفيش تطبيق بيقرا البروتوكول هنا، فسطوره بتروح للملف برضه
        _proto = sys.stderr
    except Exception:
        _CONSOLE = None

_lock = threading.Lock()


def emit(ev, **kw):
    kw["ev"] = ev
    line = json.dumps(kw, ensure_ascii=False)
    try:
        with _lock:
            _proto.write(line + "\n")
            _proto.flush()
    except Exception:
        pass


def log(msg):
    try:
        sys.stderr.write(str(msg) + "\n")
        sys.stderr.flush()
    except Exception:
        pass


SESSION = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    os.environ.get("APPDATA") or os.path.expanduser("~"), "DonorsDesktop", "wa", "session.sqlite3"
)

# qr_seen: وصل أول كود QR (يعني الاتصال قايم وجاهز للربط بالرقم)
# pair_pending: رقم مستني كود ربط، عشان نبعته بعد ما الاتصال يجهز
_state = {"client": None, "mode": "idle", "group": "", "connected": False, "groups": [],
          "qr_seen": False, "pair_pending": ""}
_lock_state = threading.Lock()

try:
    import segno
    from neonize.client import NewClient
    from neonize.events import ConnectedEv, MessageEv
    from neonize.utils import ClientName

    WA_OK = True
    WA_ERR = ""
except Exception as exc:  # المكتبات مش موجودة
    segno = None
    WA_OK = False
    WA_ERR = str(exc)


def qr_console(data):
    """يرسم كود الربط في الكونسول (الوضع المستقل بس) — ومفيش أي كلام معاه."""
    if _CONSOLE is None or segno is None:
        return
    try:
        segno.make(data).terminal(out=_CONSOLE, compact=True)
        _CONSOLE.flush()
    except Exception:
        pass


def qr_png(data):
    """يرسم كود الربط كـ PNG base64 عشان الواجهة تعرضه على طول."""
    if segno is None:
        return ""
    try:
        buf = io.BytesIO()
        segno.make(data).save(buf, kind="png", scale=6, border=2)
        return base64.b64encode(buf.getvalue()).decode()
    except Exception as exc:
        log("qr render error: %s" % exc)
        return ""


def _text_of(m):
    try:
        if m.conversation:
            return m.conversation
        if m.extendedTextMessage and m.extendedTextMessage.text:
            return m.extendedTextMessage.text
        if m.imageMessage and m.imageMessage.caption:
            return m.imageMessage.caption
        if m.videoMessage and m.videoMessage.caption:
            return m.videoMessage.caption
    except Exception:
        pass
    return "[رسالة غير نصية: صورة/ملف/صوت...]"


def _resolve_group(value):
    """يقبل اسم الجروب أو رقمه، ويرجّع رقم الجروب (JID user)."""
    value = (value or "").strip()
    if not value:
        return ""
    for g in _state["groups"]:
        if value in (g.get("id"), g.get("name")):
            return g.get("id") or value
    return value


def fetch_groups(client):
    result = []
    for _ in range(10):  # واتس اب أحيانًا محتاج ثواني للمزامنة
        try:
            for g in client.get_joined_groups():
                name = (
                    getattr(getattr(g, "GroupName", None), "Name", "")
                    or getattr(g, "Name", "")
                    or ""
                )
                result.append({"id": g.JID.User, "name": name or g.JID.User})
        except Exception as exc:
            log("groups error: %s" % exc)
        if result:
            break
        time.sleep(2)
    result.sort(key=lambda x: x["name"])
    with _lock_state:
        _state["groups"] = result
    emit("groups", items=result)
    return result


def start_client():
    if not WA_OK:
        emit("error", message="مكتبة واتس اب مش موجودة في النسخة: %s" % WA_ERR)
        return
    os.makedirs(os.path.dirname(SESSION) or ".", exist_ok=True)
    if os.environ.get("WA_RESET") == "1":
        for suffix in ("", "-wal", "-shm", "-journal"):
            try:
                os.remove(SESSION + suffix)
            except OSError:
                pass
    emit("status", state="connecting", message="بيجهّز الاتصال…")
    try:
        client = NewClient(SESSION)
    except Exception as exc:
        emit("error", message="تعذر تجهيز عميل واتس اب: %s" % exc)
        return
    _state["client"] = client

    @client.event.qr
    def on_qr(_, data_qr):
        data = data_qr.decode() if isinstance(data_qr, bytes) else str(data_qr)
        with _lock_state:
            _state["qr_seen"] = True
        emit("qr", png=qr_png(data), text=data)
        qr_console(data)

    @client.event(ConnectedEv)
    def on_connected(_, __):
        _state["connected"] = True
        emit("status", state="connected", message="متصل")
        threading.Thread(target=fetch_groups, args=(client,), daemon=True).start()
        with _lock_state:
            mode = _state["mode"]
            group = _state["group"]
        if mode == "listening":
            emit("status", state="listening", message="بيسمع للمجموعة")
            if not group:
                emit("log", message="المجموعة مش متحددة")

    @client.event(MessageEv)
    def on_message(_, ev):
        with _lock_state:
            if _state["mode"] != "listening":
                return
            group = _state["group"]
        try:
            src = ev.Info.MessageSource
            if group and src.Chat.User != group:
                # ممكن تكون المجموعة متسجلة بالاسم قبل ما القائمة توصل
                if src.Chat.User != _resolve_group(group):
                    return
            m = ev.Message
            text = _text_of(m)
            quoted_id = ""
            try:
                quoted_id = m.extendedTextMessage.contextInfo.stanzaID or ""
            except Exception:
                quoted_id = ""
            if text.strip() == "حذف" and quoted_id:
                emit("delete", id=quoted_id)
                return
            emit(
                "msg",
                time=datetime.now().strftime("%Y-%m-%d %H:%M:%S"),
                name=ev.Info.Pushname or "",
                number=src.Sender.User,
                text=text,
                id=ev.Info.ID,
                group=src.Chat.User,
            )
        except Exception as exc:
            log("message error: %s" % exc)

    def run():
        try:
            client.connect()
        except Exception as exc:
            emit("error", message="الاتصال وقف: %s" % exc)

    threading.Thread(target=run, daemon=True).start()


def do_logout():
    client = _state["client"]
    try:
        if client is not None:
            client.logout()
    except Exception as exc:
        log("logout error: %s" % exc)
    for suffix in ("", "-wal", "-shm", "-journal"):
        try:
            os.remove(SESSION + suffix)
        except OSError:
            pass
    _state["connected"] = False
    _state["qr_seen"] = False
    _state["pair_pending"] = ""
    emit("status", state="logged_out", message="تم تسجيل الخروج")


def digits_of(phone):
    return "".join(ch for ch in (phone or "") if ch.isdigit())


def do_pair(phone):
    """ربط بالرقم بدل مسح الكود: بيرجّع كود 8 خانات المستخدم بيكتبه على الموبايل.

    المكتبة (whatsmeow) بتطلب إن الاتصال يبقى قايم الأول، وأفضل بعد أول QR،
    وبتشيل أي حاجة مش رقم، وبترفض الرقم اللي بيبدأ بـ 0 أو اللي أقصر من 7 أرقام.
    """
    try:
        if not WA_OK:
            emit("pair_error", message="مكتبة واتس اب مش موجودة في النسخة: %s" % WA_ERR)
            return
        digits = digits_of(phone)
        if len(digits) <= 6:
            emit("pair_error", message="الرقم قصير: اكتبه بكود الدولة (مثال 201002105151).")
            return
        if digits.startswith("0"):
            emit("pair_error", message="شيل الصفر اللي في الأول واكتب كود الدولة (مثال 201002105151).")
            return
        client = _state["client"]
        if client is None:
            emit("pair_error", message="لازم الاتصال الأول — دوس «بدء الاستماع» وبعدها «ربط بالرقم».")
            return
        if _state["connected"]:
            emit("pair_error", message="واتس اب متصل بالفعل، مفيش حاجة للربط.")
            return
        # بنستنى الاتصال يجهز (أول QR) — من غيره whatsmeow بيرفض الربط
        for _ in range(60):
            if _state["qr_seen"] or _state["connected"]:
                break
            time.sleep(0.25)
        if not _state["qr_seen"]:
            emit("pair_error", message="الاتصال مش جاهز، جرّب «ربط بالرقم» تاني بعد لحظة.")
            return
        try:
            code = client.PairPhone(digits, True, ClientName.WINDOWS)
        except Exception as exc:
            emit("pair_error", message="تعذر الربط بالرقم: %s" % exc)
            return
        emit("pair_code", code=str(code or ""), phone=digits)
    finally:
        with _lock_state:
            _state["pair_pending"] = ""


def handle(cmd):
    name = (cmd.get("cmd") or "").strip()
    if name == "listen":
        with _lock_state:
            _state["group"] = _resolve_group(cmd.get("group") or "")
            _state["mode"] = "listening"
            connected = _state["connected"]
        if connected:
            emit("status", state="listening", message="بيسمع للمجموعة")
        else:
            # لسه مفيش ربط: بنسجل المجموعة، والاستماع بيبدأ لوحده بعد الاتصال
            emit("status", state="connecting", message="هيبدأ الاستماع بعد ما تربط واتس اب")
    elif name == "pause":
        with _lock_state:
            _state["mode"] = "idle"
        emit("status", state="paused", message="الاستماع متوقف مؤقتًا")
    elif name == "groups":
        client = _state["client"]
        if client is None:
            emit("error", message="لازم الاتصال الأول.")
        else:
            threading.Thread(target=fetch_groups, args=(client,), daemon=True).start()
    elif name == "logout":
        do_logout()
    elif name == "pair":
        # ربط بالرقم: لازم يبقى فيه مستمع شغال (الاتصال بيتعمل من listen_connect)
        with _lock_state:
            busy = bool(_state["pair_pending"])
            if not busy:
                _state["pair_pending"] = digits_of(cmd.get("phone") or "")
        if busy:
            emit("pair_error", message="فيه طلب ربط شغال بالفعل، استنى لحظة.")
        else:
            threading.Thread(
                target=do_pair, args=(cmd.get("phone") or "",), daemon=True
            ).start()
    elif name == "ping":
        emit("status", state="pong", message="")
    elif name == "quit":
        os._exit(0)


def main():
    start_client()
    for raw in sys.stdin:
        raw = raw.strip()
        if not raw:
            continue
        try:
            cmd = json.loads(raw)
        except Exception:
            log("bad command: %s" % raw)
            continue
        try:
            handle(cmd)
        except Exception as exc:
            emit("error", message=str(exc))
    # stdin اتقفل: التطبيق قفل
    os._exit(0)


if __name__ == "__main__":
    main()
