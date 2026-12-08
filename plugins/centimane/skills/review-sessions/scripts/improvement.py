"""Run the installed review-sessions helper with its assigned operation."""

from pathlib import Path
import runpy


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[3]
    runner = root / "harness-src/resources/session/improvement.py"
    raise SystemExit(runpy.run_path(str(runner))["main"](("analyze",)))
