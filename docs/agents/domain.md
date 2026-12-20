# Domain Docs

How engineering skills should consume this repo's domain documentation.

## Before exploring

- Read the [shared glossary](../../CONTEXT.md) and
  [ADR-0022](../adr/0022-typkit-workspace.md) for crate boundaries.
- Read the [decisions](../adr/) and [references](../reference/) relevant to the change.

## Layout

The glossary connects application projects, package sources, live sessions,
Dioxus and portable packs. ADRs 0018–0021 describe pack behavior; the
`PackageSource` trait in `typst-package-source`, for example, is not a pack
storage abstraction. Use the individual [crate guides](../README.md) for APIs.

## Vocabulary

Use the glossary's terms in issue titles, designs, tests, and code. Keep
pack API conventions and shared process rules in [ADR-0021](../adr/0021-api-errors-limits-and-process.md).

Flag any conflict with an existing ADR explicitly instead of silently overriding it. When a decision changes, rewrite the ADR that holds it so it stays self-contained (ADR-0021); do not add an amending or superseding ADR. Files in `docs/research/` are historical records, not current guidance.
