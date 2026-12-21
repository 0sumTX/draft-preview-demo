# One swap, two languages

A test pool quotes **995 USDT** for **1,000 USDC**. If you set your minimum to exactly 995, should the swap go through?

[The Rust fix](https://github.com/0sumTX/draft-preview-demo/pull/3) and [this Rootbit port](src/swap.root) both say yes.

## Try the Rootbit build

1. Click **Simulate** in the Draft comment on the pull request.
2. Under `check_swap`, open **Simulate on Devnet**.
3. Enter `995` for `minimum_usdt` and click **Run Simulation**. Then try `996`.

| Minimum | Expected result |
| ---: | --- |
| 994 | Accepted |
| **995** | **Accepted, exact match** |
| 996 | Rejected with `BelowMinimum` (6000) |

The quote uses fixed virtual reserves, with no fees. `199000 × 1000 / (199000 + 1000) = 995`. No wallet is needed and no tokens move.

## Reproduce it

Run `./build-rootbit.sh` with Python 3.10+, curl and shasum. If your default Python is older, run `PYTHON=python3.11 ./build-rootbit.sh`. The script checks the [Rootbit 3.4.0](https://github.com/SrMessiSOL/rootbit/releases/tag/v3.4.0) compiler download, runs [five cases](swap.cases.json) and writes `build/swap.so`. Run `cargo test --locked --lib` separately for the [Rust reference](src/lib.rs).

[GitHub Actions](.github/workflows/draft-preview.yml) sends the Rootbit binary and the [original interface](idl.json) to [Draft](https://github.com/0sumTX/draft-preview). The client still sends one little-endian `u64`, with no discriminator or accounts. The two versions share the minimum check and error 6000. Logs, malformed input errors and the Rust build's program ID check differ.
