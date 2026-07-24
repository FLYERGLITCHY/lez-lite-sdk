# GitHub setup and submission steps

## Create the implementation repo

Create an empty GitHub repository named `lez-lite-sdk`, with README off,
`.gitignore` set to `No .gitignore`, and license set to `No license`.

The local commit is already prepared. After GitHub creates the empty repository,
run:

```bash
cd /Users/xajiopx/Documents/Codex/2026-07-24/https-logos-co-lambda-prize/work/lp-0011-lez-lite-sdk
git remote add origin git@github.com:FLYERGLITCHY/lez-lite-sdk.git
git push -u origin main
```

If you use HTTPS instead of SSH:

```bash
git remote add origin https://github.com/FLYERGLITCHY/lez-lite-sdk.git
```

## When LP-0011 becomes Open

1. Finish remaining checklist items in `docs/lp-0011-checklist.md`.
2. Fork `https://github.com/logos-co/lambda-prize`.
3. Add `solutions/LP-0011.md` in your fork.
4. Link to this implementation repo, demo video, expanded macro docs, and test
   evidence.
5. Open a PR titled:

```text
Solution: LP-0011 — Minimal Rust SDK for LEZ Programs
```

## Payment

Only after Logos accepts and merges the solution PR:

1. Open the Lambda Prize payment issue template.
2. Provide the Typeform response ID requested by Logos.
3. Provide an Ethereum address for USDT payout.

Use a fresh wallet address if privacy matters, because the address is public in
the GitHub issue.
