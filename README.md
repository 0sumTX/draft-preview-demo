# draft-preview-demo

Minimal Solana program repo demonstrating [0sumTX/draft-preview@v1](https://github.com/0sumTX/draft-preview):

1. Open a PR → deploys to Solana devnet with 0 SOL via [0tx.io/draft](https://0tx.io/draft) and posts a sticky PR comment.
2. Push another commit → upgrades the same Program ID in place.
3. Close the PR → closes the lease early and reclaims devnet SOL rent.
