# draft-preview-demo

Live end-to-end showcase of [0sumTX/draft-preview@v1](https://github.com/0sumTX/draft-preview): deploying, upgrading, and tearing down a Solana devnet program from GitHub Actions with **0 SOL, no CI wallet, no RPC key, and no 0tx account**, via [0tx.io/draft](https://0tx.io/draft).

## Verified run ([PR #1](https://github.com/0sumTX/draft-preview-demo/pull/1))

One pull request exercised the full lifecycle against the same devnet Program ID ([`CaXvLsQjWjxXN1DvBhYT8td4PFj49U5AMPKmA84n63hx`](https://explorer.solana.com/address/CaXvLsQjWjxXN1DvBhYT8td4PFj49U5AMPKmA84n63hx?cluster=devnet), lease `drf_67a025ee96dbee73`), updating a single sticky PR comment across all three events:

| Event | Run | Duration | Result | Proof |
| --- | --- | --- | --- | --- |
| PR opened (`dbbdda9`) | [`49195919662`](https://github.com/0sumTX/draft-preview-demo/actions/runs/49195919662) | 2m 44s | Initial deploy (`890e5f242503`, 32 KiB) | [Deploy tx](https://explorer.solana.com/tx/5MF6CXhwUeUhrpEYBCT6zYpXuoEUxtCtJBGTL36PDLuR2H1FBJz2xiKiy2SqVRS7D6JDnjyJ6E565HNkWKSw8C73?cluster=devnet) |
| Commit pushed (`d775c75`) | [`49196425224`](https://github.com/0sumTX/draft-preview-demo/actions/runs/49196425224) | 2m 41s | In-place upgrade on same Program ID (`6a7ae1377e85`) | [Upgrade tx](https://explorer.solana.com/tx/4FCNrvdLmE3qmy4R2sHHeSEosW99hYgb9trg11CUTfDAxCf6YEXWFzMVt122VYR7VmUwYZLYaCMZP5MD18ZocVv4?cluster=devnet) |
| PR closed | [`49196818590`](https://github.com/0sumTX/draft-preview-demo/actions/runs/49196818590) | 13s | Closed lease, reclaimed **0.084823075 devnet SOL** | [PR #1 comment](https://github.com/0sumTX/draft-preview-demo/pull/1) |

*(Deploy and upgrade durations include cold Agave 3.1.14 installation and `cargo build-sbf` on `ubuntu-24.04`. Close skips toolchain installation.)*

## Try the swap on devnet

Open [the preview comment on PR #3](https://github.com/0sumTX/draft-preview-demo/pull/3#issuecomment-7885209730), click **Simulate**, and open **Simulate on Devnet** under `check_swap`. Set the minimum to `995` and run the simulation. An exact match succeeds. Try `996` to see the rejection. No tokens move.

## Cached builds

On [PR #4](https://github.com/0sumTX/draft-preview-demo/pull/4), Draft posted the [first preview in 129 seconds](https://github.com/0sumTX/draft-preview-demo/actions/runs/50664627749) and updated it in [50 seconds](https://github.com/0sumTX/draft-preview-demo/actions/runs/50664888427) and [56 seconds](https://github.com/0sumTX/draft-preview-demo/actions/runs/50665035474). These times run from job start to comment update. Each push changed the deployed code while keeping the same program ID. The [close job](https://github.com/0sumTX/draft-preview-demo/actions/runs/50665190139) ran in 10 seconds.

## What's in this repo

- [`.github/workflows/draft-preview.yml`](.github/workflows/draft-preview.yml) — calls `uses: 0sumTX/draft-preview@v1` directly from GitHub Marketplace.
- [`src/lib.rs`](src/lib.rs) — minimal native Solana program (`solana-program` 4.0.0) that reads `option_env!("DRAFT_PROGRAM_ID")` at compile time.
- [`Cargo.toml`](Cargo.toml) / [`Cargo.lock`](Cargo.lock) — locked build with platform tools v1.56 targeting sBPF v3.

## Current workflow

```yaml
- uses: 0sumTX/draft-preview@v1
  with:
    install-sbf: true
    build-cmd: cargo build-sbf --tools-version v1.56 --arch v3 -- --locked
    so-path: target/deploy/draft_hello.so
    max-bytes: 32768
    pad-to-max-bytes: true
    lease-key: ${{ secrets.DRAFT_PREVIEW_KEY }} # optional
```

Only `DRAFT_PREVIEW_KEY` (a random 32-byte string) was configured as a repository secret—used locally in the runner to AES-256-GCM encrypt the lease artifact between commits. Omit `lease-key` for zero-secret ephemeral previews that auto-reclaim on expiry.
