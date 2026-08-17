# Tasks: Valoric Bridge (v0.1)

## 1. Foundation

- [ ] 1.1 Initialize Rust CLI project with `clap` for argument parsing
- [ ] 1.2 Define IR data structures (TokenDocument, ComponentLibrary, DriftReport)
- [ ] 1.3 Implement encrypted credential store (`~/.valoric/`)
- [ ] 1.4 Set up CI (GitHub Actions: build, test, clippy)

## 2. Penpot Connector

- [ ] 2.1 Implement Penpot API client (profile, projects, files endpoints)
- [ ] 2.2 Implement design token extraction + IR normalization
- [ ] 2.3 Implement component library extraction + IR normalization
- [ ] 2.4 Implement webhook receiver endpoint (for Phase 2 prep)
- [ ] 2.5 Add `valoric connect` CLI command

## 3. Codebase Scanner

- [ ] 3.1 Implement CSS custom property scanner (Tree-sitter CSS)
- [ ] 3.2 Implement Tailwind config scanner (detect + parse config)
- [ ] 3.3 Implement JS/TS token constant scanner (Tree-sitter TS)
- [ ] 3.4 Implement SCSS variable scanner
- [ ] 3.5 Produce unified CodebaseTokenMap from all scanners

## 4. Drift Detector

- [ ] 4.1 Implement token matching engine (fuzzy name + exact value)
- [ ] 4.2 Implement drift classification (MISSING, MISMATCH, ORPHANED)
- [ ] 4.3 Implement fidelity score calculation
- [ ] 4.4 Implement drift report JSON serialization
- [ ] 4.5 Add `valoric scan` CLI command with formatted output

## 5. Code Generator

- [ ] 5.1 Implement CSS custom property generator
- [ ] 5.2 Implement Tailwind config extension generator
- [ ] 5.3 Implement TypeScript constants generator
- [ ] 5.4 Implement React component generator (from Penpot frames)
- [ ] 5.5 Implement Vue component generator
- [ ] 5.6 Implement Svelte component generator
- [ ] 5.7 Add plugin trait + registration system

## 6. PR Automation

- [ ] 6.1 Implement GitHub API client (create branch, commit, open PR)
- [ ] 6.2 Implement PR body template with drift summary table
- [ ] 6.3 Handle existing PR detection + update
- [ ] 6.4 Add `valoric fix` and `valoric pr` CLI commands

## 7. Packaging

- [ ] 7.1 Binary cross-compilation (macOS ARM, macOS x64, Linux x64, Windows x64)
- [ ] 7.2 Homebrew formula
- [ ] 7.3 Installation script (`curl | sh`)
- [ ] 7.4 README with quickstart

## 8. B2B Readiness

- [ ] 8.1 License key validation (tiers: starter, team, studio)
- [ ] 8.2 Usage telemetry (opt-in, anonymous)
- [ ] 8.3 Stripe integration for self-serve purchase
- [ ] 8.4 Terms of service + privacy policy stubs
