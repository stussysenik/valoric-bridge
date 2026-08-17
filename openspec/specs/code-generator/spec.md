# Spec: Code Generator

## ADDED Requirements

### Requirement: Token Code Generation
The system SHALL generate framework-appropriate code from a TokenDocument.

#### Scenario: Generate CSS custom properties
- **WHEN** a TokenDocument is provided with target = "css"
- **THEN** the system produces a `:root {}` block with custom properties for all tokens
- **AND** property names follow the pattern `--{category}-{name}`

#### Scenario: Generate Tailwind config extension
- **WHEN** a TokenDocument is provided with target = "tailwind"
- **THEN** the system produces a `tailwind.config.js` extension object
- **AND** maps tokens to appropriate Tailwind theme keys

#### Scenario: Generate TypeScript constants
- **WHEN** a TokenDocument is provided with target = "typescript"
- **THEN** the system produces a typed tokens module with all values
- **AND** exports both individual tokens and a merged tokens object

---

### Requirement: Component Code Generation
The system SHALL generate component implementations from Penpot component metadata.

#### Scenario: Generate React component
- **WHEN** a Penpot component with React target is provided
- **THEN** the system produces a .tsx file with typed props and design-token-based styling
- **AND** the component reproduces the layout structure from Penpot frames

#### Scenario: Generate Vue component
- **WHEN** a Penpot component with Vue target is provided
- **THEN** the system produces a .vue file with equivalent structure
- **AND** uses scoped styles with design token values

#### Scenario: Generate Svelte component
- **WHEN** a Penpot component with Svelte target is provided
- **THEN** the system produces a .svelte file with equivalent structure
- **AND** uses CSS custom properties or design token imports
