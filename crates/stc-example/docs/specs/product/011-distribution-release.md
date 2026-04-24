# ID

PRODUCT-11

# Feature Name

Distribution and release automation

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://github.com/axodotdev/cargo-dist

# Problem / Goal / Intent

Maintainer needs reproducible release automation so users can install trusted,
versioned `stc` binaries from documented channels.

# Scenarios

## Publish new version release

Maintainer triggers release and expects complete artifacts + metadata.

## Fail release with actionable CI output

Maintainer receives clear diagnostics for build/publish failure.

# Artifacts in Scope

- Release workflow configuration
- Built binaries/packages for supported targets
- Versioned release metadata/changelog assets
- CI logs for release execution

# Scenario Examples

## Example: publish patch release

Preconditions:
- Version/tag is prepared.
- Release workflow secrets/config are valid.

Action:
- Maintainer triggers release pipeline.

Postconditions:
- Versioned artifacts are built and published.
- Release notes/metadata are available.
- Users can install the published version via documented path.

# Non-goals

- Define full long-term support/version policy.
- Support every package manager in first distribution iteration.

# Acceptance Criteria

- AC-1: Release pipeline produces versioned artifacts deterministically.
- AC-2: Pipeline failures expose actionable diagnostics in CI output.
- AC-3: Published artifacts are installable via documented commands.
- AC-4: Release metadata identifies artifact version and target compatibility.

# Traceability

- AC-1 -> `tests/release/reproducible_artifacts.*` (TODO)
- AC-2 -> `tests/release/ci_failure_diagnostics.*` (TODO)
- AC-3 -> `tests/release/install_from_release_artifact.*` (TODO)
- AC-4 -> `tests/release/versioned_metadata_present.*` (TODO)
