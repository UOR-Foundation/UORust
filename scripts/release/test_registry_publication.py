"""Offline registry publication controls; no credentials or network access."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent


class RegistryPublication(unittest.TestCase):
    def execute(self, mode):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            scripts = root / "scripts/release"
            scripts.mkdir(parents=True)
            for name in ("crates.py", "publish-crates.sh"):
                shutil.copyfile(HERE / name, scripts / name)
            (scripts / "qualify_tag.py").write_text('import os\nfrom pathlib import Path\nwith Path(os.environ["TRACE"]).open("a") as f: f.write("qualify\\n")\nraise SystemExit(17 if os.environ["MODE"] == "qualification" else 0)\n')
            tools = root / "bin"
            tools.mkdir()
            for name in ("curl", "cargo", "rustup"):
                path = tools / name
                path.write_text(f"#!{sys.executable}\n" + '''import json, os, sys
from pathlib import Path
name = Path(sys.argv[0]).name
args = sys.argv[1:]
root = Path(os.environ['RUNNER_TEMP'])
mode = os.environ['MODE']
with Path(os.environ['TRACE']).open('a') as f:
    f.write(name + ' ' + ' '.join(args) + '\\n')
if name == 'rustup':
    sys.exit(0)
if name == 'cargo' and args[0] == 'metadata':
    packages = [{'name': 'uorust-certified', 'version': '0.4.1', 'dependencies': []},
                {'name': 'uorust', 'version': '0.4.1', 'dependencies': [{'name': 'uorust-certified', 'kind': None}]}]
    if mode == 'scope':
        packages.append({'name': 'other', 'version': '0.4.1', 'dependencies': []})
    print(json.dumps({'packages': packages}))
    sys.exit(0)
if name == 'cargo' and args[0] == 'publish':
    if mode == 'publish-error':
        sys.exit(42)
    (root / ('published-' + args[-1])).touch()
    sys.exit(0)
if name == 'curl':
    crate, version = args[-1].split('/')[-2:]
    published = (root / ('published-' + crate)).exists()
    status = 200 if published else 404
    if mode == 'existing' and crate == 'uorust': status = 200
    if mode == 'unavailable': status = 503
    if mode == 'transport': sys.exit(7)
    if published and mode == 'readback': status = 404
    body = {'version': {'crate': 'other' if mode == 'wrong-identity' else crate,
                       'num': version, 'yanked': False}}
    output = args[args.index('--output') + 1] if '--output' in args else args[args.index('-o') + 1]
    Path(output).write_text(json.dumps(body))
    if '--write-out' in args: print(status, end='')
    elif status != 200: sys.exit(22)
    sys.exit(0)
sys.exit(99)
''')
                path.chmod(0o755)
            trace = root / "trace"
            trace.touch()
            summary = root / "summary"
            summary.touch()
            env = dict(os.environ, PATH=str(tools) + os.pathsep + os.environ["PATH"],
                       RUNNER_TEMP=str(root), GITHUB_STEP_SUMMARY=str(summary),
                       TRACE=str(trace), MODE=mode, REPOSITORY="UOR-Foundation/UORust",
                       TAG="v0.4.1", EXPECTED_TAG_OBJECT="a" * 40, GH_TOKEN="fixture")
            env["CARGO_REGISTRY_TOKEN"] = "" if mode == "missing-token" else "fixture-only"
            run = subprocess.run(["bash", "scripts/release/publish-crates.sh"], cwd=root,
                                 env=env, capture_output=True, text=True, timeout=15)
            calls = trace.read_text().splitlines()
            publishes = [line.split()[-1] for line in calls if line.startswith("cargo publish ")]
            return run.returncode, publishes, calls, summary.read_text()

    def test_success_dependency_order_and_readback(self):
        code, published, calls, summary = self.execute("valid")
        self.assertEqual(code, 0)
        self.assertEqual(published, ["uorust-certified", "uorust"])
        self.assertEqual(calls.count("qualify"), 2)
        self.assertEqual(summary.count("published and read back"), 2)

    def test_missing_credentials(self):
        code, published, calls, summary = self.execute("missing-token")
        self.assertNotEqual(code, 0)
        self.assertEqual(calls, [])
        self.assertEqual(summary, "")

    def test_preflight_refusals_before_any_publication(self):
        for mode in ("existing", "unavailable", "transport", "scope", "qualification"):
            with self.subTest(mode=mode):
                code, published, calls, summary = self.execute(mode)
                self.assertNotEqual(code, 0)
                self.assertEqual(published, [])
                self.assertEqual(summary, "")

    def test_failed_publication_or_readback_blocks_dependent(self):
        for mode in ("publish-error", "readback", "wrong-identity"):
            with self.subTest(mode=mode):
                code, published, calls, summary = self.execute(mode)
                self.assertNotEqual(code, 0)
                self.assertEqual(published, ["uorust-certified"])
                self.assertEqual(summary, "")


if __name__ == "__main__":
    unittest.main()
