#!/usr/bin/env python3
"""Read-only diagnostic replay of the exact archived failing trial.
The alpha-renamed copy is a diagnostic counterfactual, never admission evidence.
"""
import hashlib
import json
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import sys
import tarfile
import zipfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def extract(archive, scratch):
    assert file_sha(archive) == "1e960cd9c71246c09fb61872f926a5e1260c0d306014bd5bd588a798c1f6d956"
    with zipfile.ZipFile(archive) as z:
        manifest = z.read("trace/call-gcuqhbrx/inputs.json")
        assert sha(manifest) == "b5d8a969e1d5d11511557d48ebc1d469c9902fa6dba1a4514b228a292a654691"
        expected = json.loads(manifest)["input_sha256"]
        assert len(expected) == 84
        actual = {}
        scratch.mkdir(parents=True, exist_ok=False)
        with tarfile.open(fileobj=z.open("proof-inputs.tar.gz"), mode="r|gz") as tar:
            for member in tar:
                if not member.name.startswith("mir-prove/") or member.isdir():
                    continue
                name = member.name.removeprefix("mir-prove/")
                if name == "uorust-proof-result.json":
                    continue
                path = PurePosixPath(name)
                assert not path.is_absolute() and ".." not in path.parts and member.isfile()
                assert name in expected and name not in actual
                data = tar.extractfile(member).read()
                actual[name] = sha(data)
                assert actual[name] == expected[name], name
                out = scratch.joinpath(*path.parts)
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(data)
        assert actual == expected
    print("verified 84 archived proof inputs")


def check(scratch, evidence, label):
    p = subprocess.run(
        ["lexlean", "check", "src/Behavior.lex.tex", "--diagnostic-format", "json"],
        cwd=scratch, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=90,
        check=False,
    )
    (evidence / (label + ".json")).write_bytes(p.stdout)
    (evidence / (label + ".stderr")).write_bytes(p.stderr)
    doc = json.loads(p.stdout)
    assert isinstance(doc.get("success"), bool)
    assert doc["success"] == (p.returncode == 0), "receipt/process mismatch"
    return doc


def capture(doc):
    return any(d.get("code") == "LLT4001"
               and "binder `item` in `stdAtUorustMirIntHelper`" in d.get("message", "")
               for d in doc.get("diagnostics", []))


def main():
    archive = Path(sys.argv[1]).resolve(strict=True)
    root = Path(sys.argv[2]).resolve()
    evidence = Path(sys.argv[3]).resolve(strict=True)
    original = root / "original"
    extract(archive, original)
    corrected = root / "diagnostic-counterfactual"
    # Copy before the first check, so neither package inherits SDK writes.
    shutil.copytree(original, corrected)
    before = check(original, evidence, "original-check")
    assert capture(before), "original collision must reproduce"
    path = corrected / "src/Behavior.lex.tex"
    text = path.read_text()
    assert sha(path.read_bytes()) == "ede8470e039f28088f74242b9dc73094b3ad591580ab1bfdc3df732d702b0369"
    anchor = "definition{\n  name: stdAtUorustMirIntHelper,\n"
    assert text.count(anchor) == 1
    start = text.index(anchor)
    end = text.index("\n}", start) + 2
    block = text[start:end]
    old = "Option.some item => item)"
    new = "Option.some stdAtSelected => stdAtSelected)"
    assert block.count(old) == 1
    fixed = text[:start] + block.replace(old, new) + text[end:]
    path.write_text(fixed)
    after = check(corrected, evidence, "counterfactual-check")
    result = {"original_collision": capture(before),
              "original_behavior_sha256": sha(text.encode()),
              "counterfactual_behavior_sha256": sha(fixed.encode()),
              "collision_removed": not capture(after),
              "counterfactual_check_success": after["success"],
              "remaining_diagnostics": after.get("diagnostics", []),
              "acceptance": False}
    (evidence / "replay-result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result))
    if capture(after):
        return 1
    # Another failure is evidence of the next blocker, not success.
    return 0 if after["success"] else 2


if __name__ == "__main__":
    sys.exit(main())
