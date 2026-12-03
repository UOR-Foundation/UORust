"""The model-export completeness guard's planted controls (UE-28, #15).

Runs the controls scripts/ci/check_model_export.py carries: the export the
`model-export` workflow keeps must hold exactly the two requested root
packages, foreign_model and place_write at 0.1.0, each a nonempty src/lib.rs
beside its own manifest; an empty, partial, duplicated, extra, wrong-version,
empty-source or linked export is refused.
"""
import importlib.util
from pathlib import Path
import unittest

SOURCE = Path(__file__).with_name("check_model_export.py")
spec = importlib.util.spec_from_file_location("check_model_export", SOURCE)
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)

Controls = guard.Controls

if __name__ == "__main__":
    unittest.main()
