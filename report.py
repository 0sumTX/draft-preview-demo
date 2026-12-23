"""Apply the base branch's fee policy to the recorded LiteSVM balances."""
import json
import os
from pathlib import Path
from replay import compare

out = Path("target/replay")
binary = Path(os.environ.get("DRAFT_SO_PATH", out / "candidate.so"))
result = compare(out / "base.so", binary)
print(json.dumps(result, indent=2), flush=True)
base, candidate = result["base"], result["candidate"]
if candidate["sha256"] != os.environ.get("DRAFT_SO_SHA256", candidate["sha256"]):
    raise SystemExit("The replay used a different binary.")

changed = result["status"] == "changed"
delta = candidate["trader_usdt"] - base["trader_usdt"]
summary = f'Trader {base["trader_usdt"]} → {candidate["trader_usdt"]} USDT. Fee {base["fee_usdt"]} → {candidate["fee_usdt"]} USDT.'
behavior = {"status": "failed" if changed else "matched", "summary": summary}
if changed:
    behavior["first_difference"] = {
        "case": "swap_1000_min_980",
        "expected": f'Trader {base["trader_usdt"]}, fee {base["fee_usdt"]}',
        "observed": f'Trader {candidate["trader_usdt"]}, fee {candidate["fee_usdt"]}',
        "impact": f"The trader receives {abs(delta)} USDT less." if delta < 0 else "The payout split changed.",
    }
report = {
    "schema": "0tx.draft.report.v1",
    "suite": "swap-settlement",
    "status": "failed" if changed else "passed",
    "binary_sha256": candidate["sha256"],
    "headline": "Payout split changed" if changed else "The trader receives 995 USDT",
    "summary": summary,
    "checks": {"total": 1, "passed": int(not changed), "failed": int(changed)},
    "behavior": behavior,
    "scope": "One synthetic 1,000 USDC swap in LiteSVM with a 980 USDT minimum",
    "limitations": ["Local test balances only. No token transfers or live pool."],
    "reproduce": {"command": f'./compare.sh {os.environ["BASE_SHA"]} {os.environ["PR_SHA"]}'},
}
result.update(base_commit=os.environ["BASE_SHA"], candidate_commit=os.environ["PR_SHA"])
(out / "balances.json").write_text(json.dumps(result, indent=2) + "\n")
Path(os.environ.get("DRAFT_REPORT_PATH", out / "draft.json")).write_text(json.dumps(report, indent=2) + "\n")
raise SystemExit(int(changed))
