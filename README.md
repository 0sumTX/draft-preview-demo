# Try a swap from a pull request

A test pool quotes **995 USDT** for **1,000 USDC**. Set the minimum amount you would accept and see whether the program allows the swap.

1. Click **Simulate** in the Draft comment on the pull request.
2. Under `check_swap`, open **Simulate on Devnet**.
3. Enter a whole number for `minimum_usdt` and click **Run Simulation**.

Try `994`, `995` and `996`. The quote meets the first two minimums. The last must fail with `BelowMinimum`.

## How it works

The fee-free constant-product example uses fixed virtual reserves of 199,000 units per side. The quote is `199000 × 1000 / (199000 + 1000) = 995`. Each run checks the same quote. No real pool, wallet, token transfer or signed transaction is involved.

[Draft for GitHub](https://github.com/0sumTX/draft-preview) deploys the [program](src/lib.rs) to Solana devnet and publishes its [interface](idl.json) from the [workflow](.github/workflows/draft-preview.yml). Run `cargo test --locked` locally or [add previews to your own repo](https://github.com/0sumTX/draft-preview#quick-start-copy-into-githubworkflowsdraft-previewyml).
