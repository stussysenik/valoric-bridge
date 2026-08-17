# Design: Valoric Bridge (v0.1)

## Context

Valoric Bridge is the first shipping kernel of the Valoric platform. It automates the most painful part of design systems: keeping code in sync with designs. Teams using Penpot as their design tool currently have no automated way to detect when their codebase drifts from approved designs. Bridge solves this by connecting Penpot to the codebase and producing actionable drift reports + auto-generated fixes.

## Goals / Non-Goals

**Goals:**
- Connect to any Penpot instance (cloud or self-hosted) via API
- Detect design-code drift with a single command
- Generate framework-appropriate code from Penpot designs
- Open PRs with fixes automatically
- Ship as a CLI that runs anywhere (CI, local, server)

**Non-Goals (v0.1):**
- Real-time bidirectional sync (Phase 2)
- Multi-design-tool support (Figma, Sketch — Phase 2)
- Web dashboard (Phase 3)
- Agent fleet orchestration (Phase 4)

## Architecture Decisions

### Decision 1: Rust CLI core + language-specific scanners

The CLI is written in Rust (following Zed's precedent) for:
- Single binary distribution (no runtime dependency)
- Performance on large codebases
- Easy cross-compilation for B2B deployment

Language-specific scanning uses Tree-sitter (from Zed) for accurate AST-based detection of token usage in any framework.

### Decision 2: Intermediate Representation (IR) for tokens

All Penpot tokens are normalized into a framework-agnostic IR before comparison. This allows the same drift detection engine to work regardless of how tokens are stored in the codebase (CSS vars, Tailwind, JS constants, SCSS maps).

### Decision 3: Plugin-based framework support

Code generation uses a plugin architecture. v0.1 ships with React (TSX), Vue (SFC), and Svelte plugins. Additional frameworks (Angular, Swift, Kotlin) are added as plugins without core changes.

### Decision 4: GitHub-native PR flow

Rather than building a separate review UI, v0.1 uses GitHub PRs as the delivery mechanism. This leverages existing team workflows and code review processes.

## Component Design

```
valoric-bridge/
├── src/
│   ├── main.rs              # CLI entrypoint
│   ├── connect.rs           # Penpot connection management
│   ├── scan.rs              # Codebase scanning orchestration
│   ├── detect.rs            # Drift detection engine
│   ├── generate.rs          # Code generation dispatcher
│   ├── pr.rs                # GitHub PR automation
│   └── ir.rs                # Intermediate representation
├── plugins/
│   ├── react/               # React code generation
│   ├── vue/                 # Vue code generation
│   └── svelte/              # Svelte code generation
└── scanners/
    ├── css.rs               # CSS custom properties + variables
    ├── tailwind.rs          # Tailwind config detection
    ├── js_ts.rs             # JS/TS token constants
    └── scss.rs              # SCSS variables + maps
```

## Data Flow

```
1. User: valoric connect <url> --token <t>
   → Store encrypted credentials in ~/.valoric/credentials

2. User: valoric scan --project <id> --codebase ./src
   → Fetch tokens from Penpot API
   → Scan codebase for token usage patterns
   → Compare via IR
   → Output drift report (stdout + optional JSON file)

3. User: valoric fix --report drift.json --target react
   → Read drift report
   → For each issue, generate fix via framework plugin
   → Write files to codebase (with backup)

4. User: valoric pr --report drift.json --repo org/repo
   → Generate fixes
   → Create branch: valoric/fix-drift-{timestamp}
   → Commit + push
   → Open PR with drift summary in body
```

## Security Considerations

- Penpot tokens stored encrypted at rest (AES-256-GCM)
- GitHub tokens via standard `gh` auth or PAT (never logged)
- No design data persisted after scan completion
- All network requests over TLS
- CLI runs locally — no SaaS required for v0.1

## Migration / Compatibility

- v0.1 is a standalone CLI — no migration needed
- Output format (drift report JSON) is versioned for forward compatibility
- Plugin API versioned separately from core
