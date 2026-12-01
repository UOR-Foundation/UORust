"""Removing a [[patch]] row from upstream.toml removes only that row.

Every case reads only scripts/ci/fixtures/upstream.toml (a snapshot of
upstream.toml at 28926f95, copied to a temporary directory wherever a script
writes) or an inline fixture; none reads the live root upstream.toml.
"""
import importlib.util
import io
from contextlib import redirect_stdout
import tempfile
import tomllib
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
FIXTURE = (HERE / "fixtures" / "upstream.toml").read_text(encoding="utf-8")
LINES = FIXTURE.splitlines(keepends=True)


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


rows = load("upstream_rows")
upstream = load("upstream")
repin = load("repin")

PATCH_IDS = [row["id"] for row in tomllib.loads(FIXTURE)["patch"]]
FIRST, LAST = PATCH_IDS[0], PATCH_IDS[-1]


def keep(*ranges):
    """The fixture's lines in the given 1-based inclusive ranges."""
    return "".join("".join(LINES[a - 1:b]) for a, b in ranges)


class WithoutPatch(unittest.TestCase):
    def test_last_patch_keeps_gaps_and_their_comment(self):
        self.assertEqual(LAST, "template-frame-live-controls")
        self.assertEqual(rows.without_patch(FIXTURE, LAST), keep((1, 74), (84, 105)))

    def test_first_patch_keeps_the_preamble(self):
        self.assertEqual(FIRST, "prismpm-sdk-view-closure")
        self.assertEqual(rows.without_patch(FIXTURE, FIRST), keep((1, 19), (30, 105)))

    def test_unknown_id_changes_nothing(self):
        self.assertEqual(rows.without_patch(FIXTURE, "no-such-patch"), FIXTURE)

    def test_comment_before_a_patch_is_kept(self):
        text = '[[patch]]\nid = "a"\n\n# Section.\n[[patch]]\nid = "b"\n'
        self.assertEqual(rows.without_patch(text, "b"), '[[patch]]\nid = "a"\n\n# Section.\n')

    def test_last_table_at_end_of_file_leaves_one_newline(self):
        text = '# Head.\n\n[[gap]]\nid = "g"\n\n[[patch]]\nid = "p"\nx = 1\n'
        self.assertEqual(rows.without_patch(text, "p"), '# Head.\n\n[[gap]]\nid = "g"\n')

    def test_comment_inside_a_patch_body_fails_closed(self):
        text = '[[patch]]\nid = "p"\n# note\nx = 1\n'
        with self.assertRaisesRegex(ValueError, "p"):
            rows.without_patch(text, "p")

    def test_gap_with_the_same_id_is_never_removed(self):
        text = '[[gap]]\nid = "x"\n\n[[patch]]\nid = "x"\n'
        self.assertEqual(rows.without_patch(text, "x"), '[[gap]]\nid = "x"\n')

    def test_indented_comment_and_header_after_the_row_are_kept(self):
        text = '[[patch]]\nid = "p"\n  # kept\n  [[gap]]\n  id = "g"\n'
        self.assertEqual(rows.without_patch(text, "p"), '  # kept\n  [[gap]]\n  id = "g"\n')

    def test_shapes_the_line_rule_cannot_handle_raise(self):
        shapes = [
            '[[patch]]\nwhat = "w"\nid = "p"\n',
            '[[patch]]\nid="p"\n',
            '[[patch]] # c\nid = "p"\n',
            '[[patch]]\nid = "p"\ns = """\n[[gap]]\n"""\n',
            '[[patch]]\nid = "p"\n\n[[patch]]\nid = "p"\n',
        ]
        for text in shapes:
            with self.subTest(text=text), self.assertRaises(ValueError):
                rows.without_patch(text, "p")

    def test_only_remaining_patch(self):
        text = "# Head.\n\n[[patch]]\nid = \"p\"\n"
        result = rows.without_patch(text, "p")
        self.assertEqual(result, "# Head.\n")
        self.assertNotIn("patch", tomllib.loads(result))
        self.assertEqual(repin.drop_rows(FIXTURE, PATCH_IDS), keep((1, 19), (84, 105)))


class Callers(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())

    def test_main_with_no_patches_acts_on_none(self):
        (self.root / "upstream.toml").write_text(repin.drop_rows(FIXTURE, PATCH_IDS), encoding="utf-8")
        with mock.patch.object(upstream, "ROOT", self.root), \
                mock.patch.object(upstream, "run") as run, \
                mock.patch.object(upstream, "get") as get, \
                mock.patch.object(upstream, "pull") as pull, \
                mock.patch("sys.argv", ["upstream.py"]):
            upstream.main()
        run.assert_not_called()
        get.assert_not_called()
        pull.assert_not_called()

    def test_drop_rows_and_frame_pin_use_the_rule(self):
        a, b = PATCH_IDS[1], PATCH_IDS[2]
        expected = rows.without_patch(rows.without_patch(FIXTURE, a), b)
        self.assertEqual(repin.drop_rows(FIXTURE, [a, b]), expected)
        (self.root / "upstream.toml").write_text(FIXTURE, encoding="utf-8")
        patch = {"id": LAST, "repository": "UOR-Foundation/template"}
        with mock.patch.object(upstream, "ROOT", self.root), mock.patch.object(upstream, "run") as run:
            upstream.frame_pin(patch, {"commit": "0" * 40})
        written = (self.root / "upstream.toml").read_text(encoding="utf-8")
        self.assertEqual(written, rows.without_patch(FIXTURE, LAST))
        self.assertEqual([c.args[0] for c in run.call_args_list], ["node", "scripts/ci/push.sh"])


class GapMeasurement(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        patch = mock.patch.object(upstream, "ROOT", self.root)
        patch.start()
        self.addCleanup(patch.stop)

    def write_register(self, name, text):
        path = self.root / "crates" / "uorust" / "core" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def test_empty_causes_are_unmeasured(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\ncause = "missing primitive"\n')
        self.assertIsNone(upstream.stopped_at([]))

    def test_missing_registers_are_unmeasured(self):
        self.assertIsNone(upstream.stopped_at(["missing"]))

    def test_counts_only_matching_residue_once(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\ncause = "missing primitive"\n'
                            '[[fn]]\nstatus = "translated"\n'
                            '[[fn]]\nstatus = "residue"\ncause = "unrelated"\n')
        self.write_register("frontier.toml", '[[fn]]\nstatus = "residue"\ncause = "missing primitive"\n')
        self.assertEqual(upstream.stopped_at(["missing", "missing primitive"]), 1)
        self.assertEqual(upstream.stopped_at(["another"]), 0)

    def test_retracted_register_is_not_current_inventory(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\ncause = "other"\n')
        self.write_register("retracted.toml", '[[fn]]\nstatus = "residue"\ncause = "missing"\n')
        self.assertEqual(upstream.stopped_at(["missing"]), 0)

    def test_nested_registry_inventory_is_measured(self):
        path = self.root / "crates" / "uorust" / "crates" / "example" / "module.toml"
        path.parent.mkdir(parents=True)
        path.write_text('[[fn]]\nstatus = "residue"\ncause = "missing"\n', encoding="utf-8")
        self.assertEqual(upstream.stopped_at(["missing"]), 1)

    def test_combined_register_scopes(self):
        text = '[[fn]]\nstatus = "residue"\ncause = "missing"\n'
        self.write_register("ptr.toml", text)
        for relative in ("std/io.toml", "crates/example/module.toml"):
            path = self.root / "crates" / "uorust" / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        self.assertEqual(upstream.stopped_at(["missing"]), 3)

    def test_malformed_nested_register_is_unmeasured(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\ncause = "other"\n')
        path = self.root / "crates" / "uorust" / "crates" / "example" / "bad.toml"
        path.parent.mkdir(parents=True)
        path.write_text('[[fn]\n', encoding="utf-8")
        self.assertIsNone(upstream.stopped_at(["missing"]))

    def test_malformed_register_is_unmeasured(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\ncause = "unrelated"\n')
        self.write_register("broken.toml", '[[fn]\n')
        self.assertIsNone(upstream.stopped_at(["missing"]))

    def test_missing_residue_cause_is_unmeasured(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\n')
        self.assertIsNone(upstream.stopped_at(["missing"]))

    def test_invalid_cause_prefix_is_unmeasured(self):
        self.write_register("ptr.toml", '[[fn]]\nstatus = "residue"\ncause = "missing"\n')
        self.assertIsNone(upstream.stopped_at([""]))
        self.assertIsNone(upstream.stopped_at([1]))
        self.assertIsNone(upstream.stopped_at("missing"))

    def test_non_register_toml_is_not_inventory(self):
        self.write_register("other.toml", 'version = 1\n')
        self.assertIsNone(upstream.stopped_at(["missing"]))

    def test_gap_report_and_merged_notice_distinguish_unknown(self):
        gap = {"id": "g", "repository": "owner/repo", "causes": [],
               "what": "gap", "plan": "fix", "residue": "unknown"}
        with redirect_stdout(io.StringIO()) as output:
            upstream.gaps(False, [gap])
        self.assertIn("unmeasured", output.getvalue())
        self.assertNotIn("0 register rows", output.getvalue())
        with mock.patch.object(upstream, "pull", return_value={"merged_at": "now", "merge_commit_sha": "a" * 40}), \
                mock.patch.object(upstream, "issue") as issue, redirect_stdout(io.StringIO()):
            upstream.gaps(True, [{**gap, "pull": 1}])
        self.assertIn("unmeasured", issue.call_args.args[1])


if __name__ == "__main__":
    unittest.main()
