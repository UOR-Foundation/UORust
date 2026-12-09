"""Hold the head's VR-01 inventory to measured base and head registers, as
pr_ratchet.py's `excepted` does, and print the VR-01 counts without the
listed functions. usage: vr01check.py REPO BASE_REGISTER HEAD_REGISTER"""
import importlib.util, os, sys, tomllib
repo, base_reg, head_reg = sys.argv[1:4]
spec = importlib.util.spec_from_file_location("rx", os.path.join(repo, "scripts/ci/ratchet_exceptions.py"))
rx = importlib.util.module_from_spec(spec); spec.loader.exec_module(rx)
base = rx.rows(tomllib.load(open(base_reg, "rb")))
head = rx.rows(tomllib.load(open(head_reg, "rb")))
inv = rx.read_inventory(os.path.join(repo, rx.PATH), "head inventory")
sides = {"head": head, "base": base}
problems, owed = rx.held(rx.VR_01, head, base, inv, rx.Inventory(present=True),
                         lambda side, f: sides[side][f][0] == "lifted")
print("problems:", problems or "none")
listed = inv.listed(rx.VR_01)
print("listed:", len(listed))
from collections import Counter
for name, side in (("base", base), ("head", head)):
    c = Counter(t for t, _ in side.values())
    cx = Counter(t for f, (t, _) in side.items() if f not in listed)
    print(name, dict(c), "unlifted", sum(v for k, v in c.items() if k != "lifted"),
          "| without listed: unlifted", sum(v for k, v in cx.items() if k != "lifted"))
lost = sorted(f for f in base if base[f][0] == "lifted" and f in head and head[f][0] != "lifted")
print("lifted at base, unlifted at head:", lost or "none")
new = sorted(f for f in head if f not in base)
gone = sorted(f for f in base if f not in head)
changed = sorted(f for f in head if f in base and head[f][0] != base[f][0])
for f in new: print("NEW", head[f][0], f)
for f in gone: print("GONE", base[f][0], f)
for f in changed: print("CHANGED", base[f][0], "->", head[f][0], f)
