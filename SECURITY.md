# Security

Minecraft in Rust (`KarinaFromAespa/Minecraft-in-Rust`) is a clean-room
reimplementation of Minecraft: Java Edition in Rust, built on upstream
horizon-rust. This file states how to report a vulnerability, what the
repo actually does to keep players safe, and what it deliberately trusts.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting (the repository's Security
tab → "Report a vulnerability"). Do not open a public issue for a
vulnerability. A fix lands on `main` and ships in the next tester build
for the affected version.

## What the repo actually does

- Releases are built by dispatch-only CI workflows (no push or
  pull-request triggers) with `contents: read` permissions and no
  secrets. A release archive is checked against its signed SHA-256
  checksums before the launcher installs it, and CI binary artifacts
  ship their SHA-256 alongside.
- Downloads from Mojang (game files, libraries, assets) are checked
  against the size and SHA-1 Mojang's version manifest lists; the
  client and server jars are checked against the SHA-1s the version's
  research lock pins, and Forge libraries are refused when they carry
  no SHA-1 to check against.
- Imported builds are unsigned and labelled as such. The launcher
  re-checks an imported build against the SHA-256 recorded when it was
  imported, at every launch, and refuses to start a changed binary; the
  unsigned warning is shown at first launch, not only on the Versions
  page.
- Native mods run with full access to the computer, like any program.
  The registry index is minisign-signed and every file is SHA-256
  checked; a mod installed from GitHub shows the exact commit it pins
  and is checked against that commit's tree before anything is built.
- The launcher's pre/post-launch shell commands are a designed feature
  of per-instance configuration (`Launch` in `instances.json`). No
  import path — shared instance, `.mrpack`, or modpack — sets them; a
  regression test asserts imports never produce a non-empty `Launch`.

## Trust roots and accepted risks

- Mojang's version manifest, the Java runtime index, the launcher's
  `links.json` and the mod registry's `index.json` are rooted in TLS
  (plus the pinned hashes above where a hash exists). There is no
  separate signature for those listings.
- `chrono` 0.4.x is unmaintained and a direct dependency; migrating the
  launcher and server to `jiff` or `time` is deferred, not forgotten.
  The same holds for the unmaintained transitive crates with no
  maintained replacement in the trees' dependency ranges
  (ttf-parser 0.25.1, rustls-pemfile 2.2.0, paste 1.0.15, rustybuzz
  0.20.1, zbus_names 4.3.4, zvariant 5.15.0, zvariant_derive 5.15.0).
- Java instances pass the Minecraft token on the Java command line
  (`--accessToken`): standard launcher behaviour, a short-lived token.
  The Rust game gets its token through a 0600 session file instead.
- curve25519-dalek 4.1.3 has an AVX-512 scalar-multiplication bug
  (RUSTSEC-2026-0620), but that backend compiles only under a nightly
  compiler and this repo builds on stable Rust 1.95 only, pinned by
  `rust-toolchain.toml` and by all six CI workflows — the buggy backend
  is unreachable here. Re-check before any move to nightly or to
  dalek >= 5.1.0 (via spake2 >= 0.5).
- The 1.21.7 launcher downloads Mojang's files and plays offline with
  no Microsoft account signed in. That is a deliberate, owner-approved
  divergence for tester builds (documented in
  `versions/1.21.7/docs/microsoft-account.md`); the 26.3 and 26.2
  launchers refuse to download or play without an owning account.
- The proxy password lives in the secret store (the OS keychain, or
  the launcher's encrypted secrets file), never in `settings.json`.
  The secrets file and its key are 0600 on Unix; on Windows they rely
  on the profile folder's DACL, as the code says where the modes are
  set.

## Per-version copies

The per-version `docs/security.md` files used to carry upstream
Horizon's security text, which named people, bots and checks that do
not exist in this repo. Each now points here; this file is the policy.
