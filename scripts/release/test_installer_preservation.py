"""Offline installer preservation controls; not live provenance or native qualification."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest

SOURCE = Path(__file__).resolve().parents[2] / "install.sh"
REPO = "UOR-Foundation/UORust"
NAME = "uorust-x86_64-unknown-linux-gnu"
OLD = b'#!/bin/sh\nprintf "old fixture\\n"\n'
NEW = b'#!/bin/sh\nprintf "new fixture\\n"\n'


class InstallerPreservation(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.assets = self.root / "assets"
        self.assets.mkdir()
        tree = self.root / NAME
        tree.mkdir()
        binary = tree / "uorust"
        binary.write_bytes(NEW)
        binary.chmod(0o755)
        archive = self.assets / (NAME + ".tar.gz")
        with tarfile.open(archive, "w:gz") as tar:
            tar.add(tree, arcname=NAME)
        (self.assets / "SHA256SUMS").write_text(
            hashlib.sha256(archive.read_bytes()).hexdigest() + "  " + archive.name + "\n")
        self.tools = self.root / "bin"
        self.tools.mkdir()
        self.tool("uname", """import sys
print({'-s': 'Linux', '-m': 'x86_64'}[sys.argv[1]])
""")
        self.tool("curl", """import os, pathlib, shutil, sys
args = sys.argv[1:]
dst = pathlib.Path(args[args.index('-o') + 1])
url = args[-1]
assert url.startswith('https://github.com/UOR-Foundation/UORust/releases/')
shutil.copyfile(pathlib.Path(os.environ['ASSETS']) / url.rsplit('/', 1)[-1], dst)
if os.environ['MODE'] == 'checksum' and dst.name.endswith('.tar.gz'):
    dst.write_bytes(dst.read_bytes() + b'bad')
""")
        self.tool("gh", """import json, os, pathlib, sys
args = sys.argv[1:]
pathlib.Path(os.environ['TRACE']).write_text(json.dumps(args))
assert args[:2] == ['attestation', 'verify'] and pathlib.Path(args[2]).is_file()
mode = os.environ['MODE']
repo = 'afflom/UORust' if mode == 'wrong-repo' else 'UOR-Foundation/UORust'
workflow = repo + ('/.github/workflows/other.yml' if mode == 'wrong-workflow' else '/.github/workflows/release.yml')
if mode in ('absent', 'forged'):
    sys.exit(1)
if '--repo' in args and args[args.index('--repo') + 1] != repo:
    sys.exit(1)
if '--signer-workflow' in args and args[args.index('--signer-workflow') + 1] != workflow:
    sys.exit(1)
""")

    def tool(self, name, body):
        path = self.tools / name
        path.write_text(f"#!{sys.executable}\n" + body)
        path.chmod(0o755)

    def check_install(self, mode, success=False, attestation=True, source=SOURCE):
        home = self.root / mode
        install = home / "install"
        install.mkdir(parents=True)
        target = install / "uorust"
        target.write_bytes(OLD)
        target.chmod(0o751)
        trace = home / "gh.json"
        env = {"PATH": str(self.tools) + os.pathsep + os.defpath,
               "HOME": str(home), "UORUST_INSTALL_DIR": str(install),
               "UORUST_ATTESTATION": "1", "UORUST_VERSION": "0.0.0",
               "ASSETS": str(self.assets), "TRACE": str(trace), "MODE": mode}
        p = subprocess.run(["/bin/sh", str(source)], env=env, capture_output=True,
                           text=True, timeout=10)
        self.assertEqual(p.returncode == 0, success, p.stderr)
        self.assertEqual(target.read_bytes(), NEW if success else OLD)
        self.assertEqual(target.stat().st_mode & 0o777, 0o755 if success else 0o751)
        self.assertFalse((install / "uorust.tmp").exists())
        self.assertEqual(trace.exists(), attestation)
        if attestation:
            args = json.loads(trace.read_text())
            self.assertIn("--repo", args)
            self.assertEqual(args[args.index("--repo") + 1], REPO)
            self.assertIn("--signer-workflow", args)
            self.assertEqual(args[args.index("--signer-workflow") + 1],
                             REPO + "/.github/workflows/release.yml")
        version = subprocess.check_output([str(target), "--version"], text=True).strip()
        self.assertEqual(version, "new fixture" if success else "old fixture")

    def test_valid_upgrade(self):
        self.check_install("valid", success=True)

    def test_wrong_repository(self):
        self.check_install("wrong-repo")

    def test_wrong_workflow(self):
        self.check_install("wrong-workflow")

    def test_absent_attestation(self):
        self.check_install("absent")

    def test_forged_attestation(self):
        self.check_install("forged")

    def test_checksum_failure(self):
        self.check_install("checksum", attestation=False)

    def test_planted_missing_workflow_binding(self):
        needle = ' \\\n    --signer-workflow "$repository/.github/workflows/release.yml"'
        source = SOURCE.read_text()
        self.assertEqual(source.count(needle), 1)
        plant = self.root / "plant.sh"
        plant.write_text(source.replace(needle, ""))
        with self.assertRaises(AssertionError):
            self.check_install("wrong-workflow", source=plant)
        self.assertEqual((self.root / "wrong-workflow/install/uorust").read_bytes(), NEW)


class DistributionIdentity(unittest.TestCase):
    # Source-level checks only; PowerShell execution is a native Windows gate.
    def test_workspace_distribution_urls(self):
        package = tomllib.loads((SOURCE.parent / "Cargo.toml").read_text())["workspace"]["package"]
        self.assertEqual(package["repository"], "https://github.com/" + REPO)
        self.assertEqual(package["homepage"], "https://uor-foundation.github.io/UORust/")

    def test_windows_default_repository(self):
        script = (SOURCE.parent / "install.ps1").read_text()
        self.assertIn("else { 'UOR-Foundation/UORust' }", script)

    def test_windows_workflow_binding_and_refusal_precede_install(self):
        script = (SOURCE.parent / "install.ps1").read_text()
        commands = [line.strip() for line in script.splitlines()
                    if line.strip().startswith("& gh attestation verify ")]
        self.assertEqual(commands, [
            '& gh attestation verify $zip --repo $repository --signer-workflow "$repository/.github/workflows/release.yml" | Out-Null'])
        verification = script.index(commands[0])
        refusal = script.index("if ($LASTEXITCODE -ne 0)", verification)
        self.assertLess(refusal, script.index("Expand-Archive"))
        self.assertLess(refusal, script.index("Copy-Item"))
        self.assertIn("checksum verified only; build provenance was not checked", script)


if __name__ == "__main__":
    unittest.main()
