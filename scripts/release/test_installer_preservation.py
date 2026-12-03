#!/usr/bin/env python3
"""Offline Linux x86_64 installer controls; not real attestation verification."""
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tarfile
import tempfile

source = Path(sys.argv[1]).resolve()
assert (platform.system(), platform.machine()) == ("Linux", "x86_64")
blob = subprocess.check_output(["git", "hash-object", str(source)], text=True).strip()
repo = "UOR-Foundation/UORust"
name = "uorust-x86_64-unknown-linux-gnu"
old = b'#!/bin/sh\nprintf "old fixture\\n"\n'
new = b'#!/bin/sh\nprintf "new fixture\\n"\n'
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    assets = root / "assets"
    assets.mkdir()
    tree = root / name
    tree.mkdir()
    binary = tree / "uorust"
    binary.write_bytes(new)
    binary.chmod(0o755)
    archive = assets / (name + ".tar.gz")
    with tarfile.open(archive, "w:gz") as tar:
        tar.add(tree, arcname=name)
    (assets / "SHA256SUMS").write_text(hashlib.sha256(archive.read_bytes()).hexdigest() + "  " + archive.name + "\n")
    tools = root / "bin"
    tools.mkdir()
    def executable(path, body):
        path.write_text(body)
        path.chmod(0o755)
    executable(tools / "curl", '''#!/usr/bin/python3
import os, pathlib, shutil, sys
args = sys.argv[1:]
dst = pathlib.Path(args[args.index("-o") + 1])
url = args[-1]
assert url.startswith("https://github.com/UOR-Foundation/UORust/releases/")
shutil.copyfile(pathlib.Path(os.environ["ASSETS"]) / url.rsplit("/", 1)[-1], dst)
if os.environ["MODE"] == "checksum" and dst.name.endswith(".tar.gz"):
    dst.write_bytes(dst.read_bytes() + b"bad")
''')
    executable(tools / "gh", '''#!/usr/bin/python3
import json, os, pathlib, sys
args = sys.argv[1:]
pathlib.Path(os.environ["TRACE"]).write_text(json.dumps(args))
assert args[:2] == ["attestation", "verify"] and pathlib.Path(args[2]).is_file()
mode = os.environ["MODE"]
actual_repo = "afflom/UORust" if mode == "wrong-repo" else "UOR-Foundation/UORust"
actual_workflow = actual_repo + ("/.github/workflows/other.yml" if mode == "wrong-workflow" else "/.github/workflows/release.yml")
if mode == "absent" or mode == "forged":
    sys.exit(1)
if "--repo" in args and args[args.index("--repo") + 1] != actual_repo:
    sys.exit(1)
if "--signer-workflow" in args and args[args.index("--signer-workflow") + 1] != actual_workflow:
    sys.exit(1)
sys.exit(0)
''')
    def run(case, mode, script, success, expected_attestation=True):
        home = root / case
        install = home / "install"
        install.mkdir(parents=True)
        target = install / "uorust"
        target.write_bytes(old)
        target.chmod(0o751)
        trace = home / "gh.json"
        env = {"PATH": str(tools) + ":/usr/bin:/bin", "HOME": str(home),
               "UORUST_INSTALL_DIR": str(install), "UORUST_ATTESTATION": "1",
               "UORUST_VERSION": "0.0.0", "ASSETS": str(assets),
               "TRACE": str(trace), "MODE": mode}
        p = subprocess.run(["/bin/sh", str(script)], env=env, capture_output=True, text=True, timeout=10)
        assert (p.returncode == 0) == success, (case, p.stderr)
        assert target.read_bytes() == (new if success else old), case
        assert (target.stat().st_mode & 0o777) == (0o755 if success else 0o751), case
        assert not (install / "uorust.tmp").exists(), case
        assert trace.exists() == expected_attestation, case
        actual_version = subprocess.check_output([str(target), "--version"], text=True).strip()
        assert actual_version == ("new fixture" if success else "old fixture"), case
        print(json.dumps({"case": case, "blob": blob, "exit": p.returncode,
                          "installed_version": actual_version, "attestation_invoked": trace.exists(), "pass": True}))
    run("valid-upgrade", "valid", source, True)
    for mode in ("wrong-repo", "wrong-workflow", "absent", "forged"):
        run(mode, mode, source, False)
    run("checksum", "checksum", source, False, False)
    plant = root / "plant.sh"
    needle = ' \\\n    --signer-workflow "$repository/.github/workflows/release.yml"'
    text = source.read_text()
    assert text.count(needle) == 1
    plant.write_text(text.replace(needle, ""))
    # Removing the workflow constraint allows a wrong-workflow upgrade;
    # the exact same unchanged-install assertion above would reject it.
    run("plant-detected", "wrong-workflow", plant, True)
