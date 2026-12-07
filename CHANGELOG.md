# Changelog

## v0.37.1

### Added

- Importing a profile keeps working when the engine refuses to mint a device:
  the profile is imported without a stored device and the engine draws one at
  launch, exactly as a profile created in the app does.

### Fixed

- The addons tab row in Settings uses the same quiet tab chrome as the other
  sub-pages instead of a solid highlight.
- A Gemini API key travels in the `x-goog-api-key` header instead of the query
  string, so it cannot end up in a URL log.
- Profile and entity identifiers are redacted before they reach a log line.
- Theme and custom-CSS sanitising decides what a `url()` may load by scheme
  allowlist rather than by blocking known-bad schemes.
- Release and docker workflows no longer fail on a Docker Hub login the
  repository has no credentials for.

### Security

- `serde_json` updated to 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.
- GitHub Actions pinned to commit SHAs, the version probe runs over https, and
  the Xray archive is only accepted from the pinned GitHub release.
- Every open code-scanning alert is closed: fixed in code, or dismissed with a
  written reason where the alert describes an upstream format or a test.

## v0.37.0

### Added

- Trash over the API: list trashed profiles and entities, restore one, delete
  one for good, and empty the trash.
- Traffic over the API: live snapshots per profile, and clearing one record or
  all of them.
- More of the profiles API: capabilities (read and probe), device generation,
  runtime state, and tabs (list, open, select, close).
- Proxy and VPN checks over the API: proxies, proxy chains, VPNs and
  subscription nodes.

### Changed

- This local build serves every feature: no plan check refuses a launch, a
  fingerprint or a command, and the account page shows the profile count as
  unlimited.
- A profile's device is drawn by the engine at launch instead of at creation,
  so creating a profile spends no fingerprint slot and cannot be refused.
- A draft or generation refusal carries `Retry-After` and names the wait in
  its body, so a client knows when to ask again.
- The Linux tray icon carries a grey outline instead of a white one, so the
  glyph stays readable on light and dark panels.

## v0.1.0

- Initial release of NullFrame.
