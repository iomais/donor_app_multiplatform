"""Load the original Python program headless (GUI stubbed) to use as a reference oracle."""
import sys, types, importlib.util

class _Dummy:
    def __init__(self, *a, **k): pass
    def __getattr__(self, name): return _Dummy()
    def __call__(self, *a, **k): return _Dummy()
    def __mro_entries(self, bases): return (object,)

class _StubModule(types.ModuleType):
    def __getattr__(self, name):
        if name.startswith("__"): raise AttributeError(name)
        return _Dummy

def load(path="/downloads/donor_original-ff859cb3.py"):
    for name in ["tkinter","tkinter.ttk","tkinter.font","tkinter.messagebox","tkinter.filedialog",
                 "tkinterdnd2","segno","neonize","neonize.client","neonize.events"]:
        sys.modules[name] = _StubModule(name)
    spec = importlib.util.spec_from_file_location("donor", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m

if __name__ == "__main__":
    m = load()
    print("LOADED ok")
