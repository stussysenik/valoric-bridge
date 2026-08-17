# Valoric Bridge

> The always-on design-to-code agent. Watches Penpot designs, detects drift from your codebase, and auto-opens PRs with pixel-perfect fixes.

## Quick Start

```bash
# Install the CLI
curl -fsSL install.valoric.dev | sh

# Connect to Penpot
valoric connect https://penpot.example.com --token <your-token>

# Scan for drift
valoric scan --project <id> --codebase ./src

# Auto-fix and open PR
valoric pr --report drift.json --repo org/repo
```

## Architecture

```
apps/web/     → Svelte product surface (landing + dashboard)
apps/cli/     → Rust CLI engine (connect, scan, detect, generate, PR)
openspec/     → Specs and change tracking
```

## Development

```bash
# Web app
npm run dev

# CLI (Rust)
cd apps/cli && cargo run -- --help
```

## Pricing

| Tier | Price | Scope |
|------|-------|-------|
| Starter | $49/mo | 1 project, weekly scans |
| Team | $149/mo | 3 projects, daily scans, auto-PR |
| Studio | $499/mo | Unlimited, real-time webhooks |

## License

MIT
