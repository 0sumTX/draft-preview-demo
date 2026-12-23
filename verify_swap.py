"""Run the swap's host tests and give Draft a summary of the boundary cases."""
import json
import os
import subprocess
from pathlib import Path

run = subprocess.run(
    ["cargo", "test", "--locked", "--lib", "--", "--format=pretty", "--color=never"],
    stdout=subprocess.PIPE, text=True,
)
print(run.stdout, end="")
if run.returncode:
    raise SystemExit(run.returncode)

# Name each required test so a deleted or filtered test cannot count as a pass.
required = (
    "accepts_output_equal_to_the_minimum",
    "rejects_output_below_the_minimum",
)
for name in required:
    if f"test tests::{name} ... ok" not in run.stdout.splitlines():
        raise SystemExit(f"Missing swap check for {name}")

report = {
    "schema": "0tx.draft.report.v1",
    "suite": "swap-minimum",
    "status": "passed",
    "headline": "995 accepted. 996 rejected.",
    "summary": "The pool quotes 995 USDT for 1,000 USDC. Raising the minimum by one returns BelowMinimum.",
    "checks": {"passed": len(required), "total": len(required)},
    "scope": "Two Rust host checks on fixed reserves",
    "limitations": ["Host tests exercise the source. Try the compiled program separately on devnet. No tokens move."],
    "reproduce": {"command": "cargo test --locked --lib"},
}
Path(os.environ.get("DRAFT_REPORT_PATH", "target/draft-report.json")).write_text(json.dumps(report))
