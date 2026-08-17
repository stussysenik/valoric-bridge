# Spec: PR Automation

## ADDED Requirements

### Requirement: GitHub Integration
The system SHALL authenticate with GitHub and create pull requests with generated fixes.

#### Scenario: Create drift fix PR
- **WHEN** a drift report contains fixable issues
- **THEN** the system creates a new branch, applies generated fixes, and opens a PR
- **AND** the PR description includes a summary of drift findings and fix details

#### Scenario: PR includes visual diff summary
- **WHEN** a PR is created for token mismatches
- **THEN** the PR body includes a markdown table showing before/after values
- **AND** links to the affected Penpot file for reference

#### Scenario: Handle existing PRs
- **WHEN** an open PR already exists for the same drift report
- **THEN** the system updates the existing PR with new commits instead of creating duplicates

---

### Requirement: CLI Interface
The system SHALL expose a CLI for all operations.

#### Scenario: Connect command
- **WHEN** a user runs `valoric connect <penpot-url> --token <token>`
- **THEN** the system validates and stores the connection

#### Scenario: Scan command
- **WHEN** a user runs `valoric scan --project <id> --codebase <path>`
- **THEN** the system produces a drift report on stdout
- **AND** exits with code 0 if no drift, 1 if drift detected

#### Scenario: Fix command
- **WHEN** a user runs `valoric fix --report <path> --target <framework>`
- **THEN** the system generates fix files in the codebase

#### Scenario: PR command
- **WHEN** a user runs `valoric pr --report <path> --repo <owner/name>`
- **THEN** the system opens a GitHub PR with the generated fixes
