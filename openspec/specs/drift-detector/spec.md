# Spec: Drift Detector

## ADDED Requirements

### Requirement: Codebase Scanner
The system SHALL scan a target codebase to extract design token usage and component implementation patterns.

#### Scenario: Scan for token usage
- **WHEN** a codebase path is provided
- **THEN** the system scans CSS files, Tailwind config, and JS/TS constants for token-like values
- **AND** produces a CodebaseTokenMap referencing source locations

#### Scenario: Scan for component implementations
- **WHEN** a Penpot component library is provided alongside a codebase
- **THEN** the system matches components by name similarity and prop structure
- **AND** identifies corresponding source files for each component

---

### Requirement: Diff Engine
The system SHALL compare design tokens against codebase token usage and produce a structured drift report.

#### Scenario: Detect missing tokens
- **WHEN** a design token exists in Penpot but has no corresponding value in the codebase
- **THEN** the drift report includes a MISSING entry with the token name and suggested implementation

#### Scenario: Detect value mismatches
- **WHEN** a token exists in both Penpot and the codebase but with different values
- **THEN** the drift report includes a MISMATCH entry with both values and the file location

#### Scenario: Detect unused tokens
- **WHEN** a codebase token has no corresponding design token in Penpot
- **THEN** the drift report includes an ORPHANED entry flagging potential dead code

#### Scenario: Generate summary
- **WHEN** a drift report is complete
- **THEN** the system produces a summary with counts: total, matched, missing, mismatched, orphaned
- **AND** a fidelity score (0-100) representing design-code alignment
