"""Check the two root package files required by contributor PR #15.

Completeness only: not proof replay, SDK identity, or source equivalence.
"""
import argparse
import hashlib
import json
import tempfile
import tomllib
import unittest
from pathlib import Path

EXPECTED = {"foreign_model", "place_write"}


def inventory(root):
    root = Path(root)
    if not root.is_dir() or root.is_symlink():
        raise ValueError("missing or linked package directory")
    found = {}
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"linked export entry: {path}")
        if not path.is_file() or path.name != "lib.rs" or path.parent.name != "src":
            continue
        manifest = path.parent.parent / "Cargo.toml"
        if not manifest.is_file() or manifest.is_symlink():
            raise ValueError(f"missing package manifest: {path}")
        package = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]
        name = package["name"]
        if name not in EXPECTED or name in found or package.get("version") != "0.1.0":
            raise ValueError(f"unexpected or duplicate package: {name}")
        source = path.read_bytes()
        if not source.strip():
            raise ValueError(f"empty source: {name}")
        found[name] = {
            "source": str(path.relative_to(root)),
            "source_sha256": hashlib.sha256(source).hexdigest(),
            "manifest_sha256": hashlib.sha256(manifest.read_bytes()).hexdigest(),
        }
    if set(found) != EXPECTED:
        raise ValueError(f"missing packages: {sorted(EXPECTED - found.keys())}")
    return found


class Controls(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def package(self, name, directory=None, version="0.1.0", source=b"pub fn f() {}\n"):
        path = self.root / (directory or name)
        (path / "src").mkdir(parents=True)
        (path / "src/lib.rs").write_bytes(source)
        (path / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "{version}"\n')
        return path

    def pair(self):
        self.package("foreign_model")
        self.package("place_write")

    def test_complete(self):
        self.pair()
        self.assertEqual(set(inventory(self.root)), EXPECTED)

    def test_empty(self):
        with self.assertRaisesRegex(ValueError, "missing packages"):
            inventory(self.root)

    def test_one_root(self):
        self.package("foreign_model")
        with self.assertRaisesRegex(ValueError, "missing packages"):
            inventory(self.root)

    def test_missing_manifest(self):
        self.pair()
        (self.root / "place_write/Cargo.toml").unlink()
        with self.assertRaisesRegex(ValueError, "missing package manifest"):
            inventory(self.root)

    def test_duplicate(self):
        self.pair()
        self.package("foreign_model", directory="duplicate")
        with self.assertRaisesRegex(ValueError, "duplicate package"):
            inventory(self.root)

    def test_wrong_version(self):
        self.package("foreign_model")
        self.package("place_write", version="9.9.9")
        with self.assertRaisesRegex(ValueError, "unexpected or duplicate"):
            inventory(self.root)

    def test_extra(self):
        self.pair()
        self.package("extra")
        with self.assertRaisesRegex(ValueError, "unexpected or duplicate"):
            inventory(self.root)

    def test_empty_source(self):
        self.package("foreign_model")
        self.package("place_write", source=b" \n")
        with self.assertRaisesRegex(ValueError, "empty source"):
            inventory(self.root)

    def test_link(self):
        self.pair()
        (self.root / "linked").symlink_to(self.root / "foreign_model", target_is_directory=True)
        with self.assertRaisesRegex(ValueError, "linked export entry"):
            inventory(self.root)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("packages", nargs="?", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        unittest.main(argv=["check_model_export.py"], verbosity=2)
    elif args.packages is None:
        parser.error("packages or --self-test required")
    else:
        print(json.dumps(inventory(args.packages), sort_keys=True, indent=2))
