# Changelog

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
