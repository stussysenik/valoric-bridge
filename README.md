# Valoric Zed Onlook Penpot

Rust scanners read Penpot drift and open the pull request that fixes it.

**Reviewed 2026-11-27** · 2026-08-17 → 2026-08-17 · 12 commits

- **What it is** — Valoric Bridge: a Svelte product surface plus a Rust CLI for connect, scan, detect, generate, and PR.
- **Focus** — Closes the gap between a design change and the code change it demands without a hand-written ticket.
- **Learning outcome** — Point the CLI at Penpot, scan a codebase, generate fixes, and open the resulting PR.
- **Innovation** — Tree-sitter scanners inspect CSS, Tailwind, and JS/TS before fix generation, so drift reports describe code rather than comparing screenshots.
- **Build** — one-day build, 12 commits

## Screenshots / evidence

```text
Usage: valoric <COMMAND>

Commands:
  scan     Scan codebase for design drift
  fix      Generate fix files from drift report
```

## Run

```bash
npm run dev
cd apps/cli && cargo run -- --help
valoric connect https://penpot.example.com --token <your-token>
valoric scan --project <id> --codebase ./src
valoric pr --report drift.json --repo org/repo
```

## Details

- Pricing tiers: Starter $49/mo, Team $149/mo, Studio $499/mo.
