# Did the trader get the right amount?

A trader swaps **1,000 USDC** and sets a minimum of **980 USDT**. The test pool quotes at par and charges one 0.5% fee. The trader should receive **995 USDT** and the fee vault should receive **5 USDT**.

A payout of 990 also clears the minimum. The five Rust tests cover quote boundaries, malformed input, conservation and the minimum. They never check exactly how the payout is split. The replay does.

This is a deliberately constructed example. LiteSVM runs compiled Solana programs against a synthetic ledger. No live pool, real tokens, wallet, RPC connection or deployment is involved in the replay.

## Replay the swap

Use Python 3.11+, Cargo and Solana's `cargo-build-sbf` with platform tools v1.56. From the base branch of this demo, install the local runtime once.

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install solders==0.29.0
```

Run the comparison from the PR comment. The two arguments are the base and candidate commits. Both must be available in the local clone. The first build can download compiler tools and Cargo dependencies.

- `target/replay/balances.json` records both program digests, the measured balance changes, and compute usage.
- `target/replay/draft.json` records the result for the [Draft GitHub Action](https://github.com/0sumTX/draft-preview).
- A comparison that ran to completion exits 1 for a changed split or 0 for a match. An execution error is inconclusive.

## What actually runs

[One workflow](.github/workflows/draft-preview.yml) runs the PR's Rust tests in one job. A second job uses Draft v1.4.0 in offline verify mode to run this project's comparison. The base branch supplies the verifier and the rule. Only the program is rebuilt from each revision.

[The replay](replay.py) starts two fresh instances with identical ledger bytes, program address and instruction inputs. It reads the trader and fee vault balances after execution. A changed payout fails the check even if both transactions succeed. Only the single synthetic swap is covered.

The diagrams in `art/` visualize the local replay. The 0txio App posts a reviewed summary of the CI results for this demo. Installing the Action alone does not enable App-authored reviews.
