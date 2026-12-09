"""Exercise the real release generator on repository inputs and planted failures."""
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
GENERATOR = Path(__file__).with_name("release.py")
INPUTS = (".github/workflows/release.yml", ".github/workflows/install.yml",
          ".github/workflows/release-formula.yml", "Cargo.toml", "README.md")


class ReleaseModelTests(unittest.TestCase):
    def run_generator(self, mutate=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in INPUTS:
                dest = root / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes((ROOT / name).read_bytes())
            (root / "app/src").mkdir(parents=True)
            if mutate:
                name, old, new = mutate
                path = root / name
                contents = path.read_text()
                self.assertIn(old, contents)
                path.write_text(contents.replace(old, new, 1))
            result = subprocess.run([sys.executable, "-I", str(GENERATOR), str(root)],
                                    capture_output=True, text=True)
            model = root / "app/src/Release.lex.tex"
            return result, model.read_text() if model.exists() else "", (
                root / "README.md").read_text()

    def test_current_release_contract(self):
        result, model, readme = self.run_generator()
        self.assertEqual(result.returncode, 0, result.stderr)
        targets = re.findall(r'record ReleaseTarget \{triple := "([^"]+)".*?required := (true|false)\}', model)
        self.assertEqual(len(targets), 5)
        self.assertTrue(all(required == "true" for _, required in targets))
        for target, _ in targets:
            self.assertRegex(readme, r"\| " + re.escape(chr(96) + target + chr(96)) + r" \|[^\n]+\| yes \|")
        self.assertIn('"platforms.json"', model)
        self.assertIn("Release::distributionChannels/homebrew/source", model)
        self.assertIn(".github/workflows/release-formula.yml", model)

    def test_refuse_softened_build(self):
        result, _, _ = self.run_generator((".github/workflows/release.yml",
                                           "    needs: qualify\n",
                                           "    needs: qualify\n    continue-on-error: true\n"))
        self.assertNotEqual(result.returncode, 0)

    def test_refuse_optional_target(self):
        result, _, _ = self.run_generator((".github/workflows/release.yml",
                                           "            runner: windows-2025\n",
                                           "            runner: windows-2025\n            optional: true\n"))
        self.assertNotEqual(result.returncode, 0)

    def test_refuse_missing_publish_dependency(self):
        result, _, _ = self.run_generator((".github/workflows/release.yml",
                                           "    needs: [qualify, build]",
                                           "    needs: qualify"))
        self.assertNotEqual(result.returncode, 0)

    def test_refuse_unbound_formula(self):
        result, _, _ = self.run_generator((".github/workflows/release-formula.yml",
                                           "  formula:\n", "  unknown:\n"))
        self.assertNotEqual(result.returncode, 0)

    def test_refuse_unchecked_platform_manifest(self):
        result, _, _ = self.run_generator((".github/workflows/release.yml",
                                           "sha256sum platforms.json >>SHA256SUMS",
                                           "true"))
        self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
