# Valoric — The 24/7 Designer OS

> An agentic factory that lives between your design tool and your codebase.
> Designs go in. Production code comes out. No handoff drama.

## Vision

Valoric is the **always-on design-to-code agent** for product teams.
Think of it as a 24/7 junior designer + frontend developer that:

- Watches your Penpot designs for changes
- Understands your component architecture (React/Vue/Svelte)
- Generates pixel-perfect code matching your design tokens
- Opens PRs automatically when designs drift from implementation
- Runs entirely in your infra or ours

**Full vision:** A company OS where AI agents handle the entire design-to-deploy pipeline — from design token propagation to component generation to visual regression testing to deployment.

**Tiny kernel (v0.1):** "Valoric Bridge" — Automated design-to-code drift detection + PR generation. Chargeable from day one.

---

## The Three Pillars

| Pillar | Source | Role |
|--------|--------|------|
| **Design** | Penpot | Source of truth — design tokens, components, layouts |
| **Translation** | Onlook | Framework engine — visual understanding, code generation |
| **Delivery** | Zed | Agent runtime — AI operations, collaboration, editing |

Valoric sits at the intersection. It connects these three into a single pipeline.

---

## v0.1 Kernel: Valoric Bridge

### What it does

A CLI + lightweight web dashboard that:

1. **Connects** to a Penpot workspace (via API + webhooks)
2. **Scans** design tokens, components, and layout specs
3. **Detects drift** — compares design specs against actual codebase implementation
4. **Generates fixes** — AI produces component code matching designs
5. **Opens PRs** — one-click or auto, with visual diffs

### Why B2B pays for this

- Design system drift costs teams **10-20 hours/week** in manual reconciliation
- Agencies **bill for handoff** — automate it, keep the margin
- Product teams **ship faster** when design and code never diverge
- Compliance/audit: prove your UI matches the approved design

### Pricing kernel

| Tier | Price | Scope |
|------|-------|-------|
| Starter | $49/mo | 1 project, weekly scans, drift reports |
| Team | $149/mo | 3 projects, daily scans, auto-PR |
| Studio | $499/mo | Unlimited, real-time webhooks, custom agents |

---

## Architecture (v0.1)

```
┌─────────────┐     ┌──────────────┐     ┌─────────────┐
│   Penpot    │────▶│   Valoric    │────▶│   GitHub    │
│  (designs)  │     │   Bridge     │     │   (PRs)     │
└─────────────┘     └──────┬───────┘     └─────────────┘
                           │
                    ┌──────▼───────┐
                    │  Framework   │
                    │   Engine     │
                    │  (Onlook     │
                    │   derived)   │
                    └──────────────┘
```

### Components

1. **Penpot Connector** — API client + webhook receiver for design changes
2. **Drift Detector** — Compares Penpot tokens/components against codebase
3. **Code Generator** — Uses framework engine to produce matching implementations
4. **PR Automation** — GitHub integration with visual diffs
5. **Agent Runtime** — Zed-derived agent orchestration for complex workflows

---

## Implementation Plan

See `openspec/` for the full specification.

### Phase 1: Bridge (v0.1 — 2 weeks)
- Penpot API connector
- Token extraction + codebase scanning
- Drift report (CLI output)
- GitHub PR generation

### Phase 2: Agents (v0.2 — 4 weeks)
- Auto-PR on design change
- Design token propagation
- Component generation from Penpot frames
- Webhook-driven pipeline

### Phase 3: Platform (v0.3 — 8 weeks)
- Web dashboard (Zed-inspired UI)
- Multi-framework support (React, Vue, Svelte)
- Visual regression integration
- Team collaboration features

### Phase 4: Factory (v1.0 — ongoing)
- Always-on agent fleet
- Custom agent workflows (Fission AI style)
- MCP server for third-party integrations
- Enterprise SSO + audit logs

---

## The Moat

1. **Design-code fidelity** — We don't generate generic UI. We reproduce YOUR design system exactly.
2. **Framework-native output** — Not a new abstraction. Real React/Vue/Svelte code.
3. **Agentic persistence** — Not a one-shot converter. An always-on agent that maintains parity.
4. **Open core** — Bridge is free. Agents are paid. Scale is enterprise.
