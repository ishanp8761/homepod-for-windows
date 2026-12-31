# Contributing to HomePod for Windows

Thank you for helping improve HomePod for Windows!

## Development Prerequisites (Windows)

1. Install [Rust (stable)](https://rustup.rs/) with the `x86_64-pc-windows-msvc` target.
2. Install Visual Studio Build Tools with the **Desktop development with C++** workload and Windows 10/11 SDK.
3. Optional security tools: `cargo install cargo-audit cargo-deny`.

## Local Verification Commands

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo audit
cargo deny check advisories licenses bans sources
cargo build --release --target x86_64-pc-windows-msvc
```

## Policies
- [Code of Conduct](CODE_OF_CONDUCT.md) · [Privacy Policy](PRIVACY.md) · [Terms of Use](TERMS.md) · [Security](SECURITY.md)

---

## Toolchain & Checks

Contributors should target Rust `1.80+` and verify `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets` before opening a PR.

## 60-Language Documentation Parity
All 13 documentation suites under `docs/` are maintained across 60 languages. When editing English core docs, keep technical identifiers, CLI flags, and security guidance aligned across translations, and run:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
bash -n installer/linux/*.sh
```
