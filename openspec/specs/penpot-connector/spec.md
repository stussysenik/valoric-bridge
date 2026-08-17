# Spec: Penpot Connector

## ADDED Requirements

### Requirement: Penpot API Client
The system SHALL provide a Penpot API client that authenticates via access token and retrieves design token data, component libraries, and file metadata.

#### Scenario: Authenticate with Penpot
- **WHEN** a user provides a Penpot instance URL and access token
- **THEN** the system stores credentials securely and validates connectivity
- **AND** the system returns the accessible project list

#### Scenario: Fetch design tokens
- **WHEN** a connected Penpot project is selected
- **THEN** the system retrieves all design tokens (colors, typography, spacing, effects)
- **AND** returns them in a normalized TokenDocument structure

#### Scenario: Fetch component library
- **WHEN** a connected Penpot project has component libraries
- **THEN** the system retrieves all components with their variants and properties
- **AND** returns them in a normalized ComponentLibrary structure

#### Scenario: Fetch file metadata
- **WHEN** a Penpot file is specified
- **THEN** the system retrieves page structure, frame hierarchy, and element metadata
- **AND** returns them in a normalized FileStructure

---

### Requirement: Webhook Receiver
The system SHALL expose a webhook endpoint that accepts Penpot file-change events and triggers downstream processing.

#### Scenario: Receive file change webhook
- **WHEN** Penpot sends a `file-modified` event to the webhook URL
- **THEN** the system validates the payload signature
- **AND** enqueues a drift-detection job for the affected file

#### Scenario: Reject unverified webhooks
- **WHEN** a webhook payload fails signature verification
- **THEN** the system returns 401 and logs the rejection
- **AND** does not enqueue any processing

---

### Requirement: Token Normalization
The system SHALL normalize Penpot design tokens into a framework-agnostic intermediate representation.

#### Scenario: Normalize color tokens
- **WHEN** Penpot color tokens include hex, rgba, and hsl values
- **THEN** the system converts all values to a canonical `{name, value, type}` structure
- **AND** preserves the original Penpot reference ID

#### Scenario: Normalize typography tokens
- **WHEN** Penpot typography tokens include font family, size, weight, line-height
- **THEN** the system produces a structured typography token with all properties
- **AND** converts relative units (rem, em) to pixel values for comparison
