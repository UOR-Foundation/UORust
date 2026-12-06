"""Exact, non-admitting helper-policy diagnostic. Never write a register."""
import hashlib
import json
import pathlib
import sys
import zipfile

archive = pathlib.Path(sys.argv[1])
trial = pathlib.Path(sys.argv[2])
evidence = pathlib.Path(sys.argv[3])
assert hashlib.sha256(archive.read_bytes()).hexdigest() == "8cacd8f2e8764937e0e30baad1f84ca158288da82ba1e81b67f135b7ef7b80f9"
name = "stdSliceIterIterFindClosureCratesUorustSrcMirIntRs3902539028MirIntHelper"
with zipfile.ZipFile(archive) as z:
    manifest = z.read("evidence.sha256").decode().splitlines()
    assert len(manifest) == 47
    for row in manifest:
        digest, path = row.split("  ", 1)
        assert hashlib.sha256(z.read(path.removeprefix("./"))).hexdigest() == digest, path
    raw = z.read("helper/Behavior.lex.tex")
    receipt = z.read("helper/verify.json")
assert hashlib.sha256(raw).hexdigest() == "bae1afaafe2be25375aae7d00eabd1fcdca08f14f74336c421ecc12e0bbf736d"
d = json.loads(receipt)
assert d["success"] is False and d["exit_code"] == 1 and len(d["diagnostics"]) == 1
obs = d["diagnostics"][0]
assert obs["code"] == "LLV7005" and obs["primary"]["path"] == "src/Behavior.lex.tex"
assert obs["message"] == f"`Uorust.Behavior.{name}` violates its none axiom policy: observed [Quot.sound, propext]"
text = raw.decode()
anchor = f"definition{{\n  name: {name},\n"
assert text.count(anchor) == 1
start = text.index(anchor)
end = text.index("\n}", start)
block = text[start:end]
assert "axioms:" not in block
edited = text[:end] + ",\n  axioms: [Quot.sound, propext]" + text[end:]
assert edited[:end] == text[:end] and edited[end + len(",\n  axioms: [Quot.sound, propext]"):] == text[end:]
evidence.mkdir(parents=True, exist_ok=True)
(evidence / "original-Behavior.lex.tex").write_bytes(raw)
(evidence / "original-verify.json").write_bytes(receipt)
(evidence / "Behavior.lex.tex").write_text(edited, encoding="utf-8")
(trial / "src/Behavior.lex.tex").write_text(edited, encoding="utf-8")
(evidence / "policy-delta.json").write_text(json.dumps({"declaration": name, "observed": ["Quot.sound", "propext"], "source": "exact retained verifier diagnostic", "original_sha256": hashlib.sha256(raw).hexdigest(), "edited_sha256": hashlib.sha256(edited.encode()).hexdigest(), "acceptance": False}, indent=2) + "\n")
