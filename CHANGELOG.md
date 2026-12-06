# Changelog

All notable changes to Konneva are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project intends to follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Internal product/engineering plan and phased implementation checklist (kept out of the public repository).
- Branding assets: 1024×1024 Konneva app icon in SVG and PNG.
- Phase 0 discovery scaffolding: capture guide, protocol template, fixture layout, HAR report generator, sanitization helper, secret scan, device-test-log template, stack-decision template and threat-model draft.
- Conformance scenario format, Windows/Linux packaging notes and a Linux `.desktop` template.
- Synthetic Sophos-like fixtures and a local mock portal server for development. These are synthetic and must not be treated as protocol truth.
- Initial CI check for repository secrets and mock-portal syntax.

### Changed

- Confirmed v1 scope: Konneva + Sophos, Windows 11 + Linux, distribution to other students.
- Elevating Windows signing and release distribution to a v1 release requirement.
