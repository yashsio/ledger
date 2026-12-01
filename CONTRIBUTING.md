# Contributing to Ledger

Thank you for your interest in contributing to Ledger. This document explains how
to set up a development environment, propose changes, and submit pull requests.

Ledger is a desktop accounting and invoicing application written in Rust with
[iced](https://iced.rs). Contributions of all sizes are welcome: bug fixes,
documentation improvements, new features, and tests.

## Code of Conduct

Be respectful and constructive. Harassment, discrimination, or abusive behavior
is not tolerated. Maintainers may remove comments or contributions that violate
this standard.

## Getting started

### Prerequisites

- Rust (stable), as pinned in `rust-toolchain.toml`
- Cargo
- On Linux: the GUI/X11/Wayland development packages listed in
  `.github/actions/setup-linux/action.yml`

Optional but recommended:

- `nix` (the project ships a `flake.nix` development shell)
- `git`

### Clone and build

```bash
git clone https://github.com/yashsio/ledger.git
cd ledger
cargo build
```

For a release build:

```bash
cargo build --release
```

### Run the application

```bash
cargo run
```

## Development workflow

1. Fork the repository and create a feature branch from `main`:

   ```bash
   git checkout -b feat/short-description
   ```

2. Make focused, minimal changes. Avoid mixing unrelated refactors with feature
   work.

3. Add or update tests for any behavior change.

4. Run the full check suite before opening a pull request:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --all-targets --locked
   ```

5. Open a pull request against `main` with a clear title and description.

## Coding standards

- Format all code with `rustfmt` (`cargo fmt --all`).
- Clippy must pass with warnings denied (`-D warnings`).
- Prefer small, well-named functions and modules that match the existing
  structure (`src/db`, `src/models`, `src/ui`, `src/pdf`).
- Keep public APIs documented where they are not self-explanatory.
- Do not introduce new dependencies without a clear justification; prefer
  crates already in `Cargo.lock`.
- Database changes must be backward compatible: add columns/tables in
  `Database::migrate()` using `ensure_column` (or equivalent) rather than
  recreating tables, and update `row_to_*` mappers accordingly. Bump
  `SCHEMA_VERSION` when the schema changes; the app refuses to open databases
  from a newer schema version.
- Invoice and payment mutations must stay inside `unchecked_transaction` and
  write an `audit_log` entry in the same transaction. Never edit or delete
  audit rows: the table is append-only by trigger.
- PDF changes should remain deterministic and not depend on external fonts or
  files at runtime; embedded assets belong under `assets/`.

## Tests

- Unit tests live next to the code they cover (`#[cfg(test)] mod tests`).
- Integration-style checks use the in-memory SQLite database (`Database::open`
  with `:memory:`).
- PDF layout tests use `layout_pages` and should assert structural properties
  rather than exact byte output.
- When fixing a bug, add a regression test when practical.

## Commit messages

Use clear, imperative commit messages, optionally scoped:

```
feat: add payment details to invoice PDF
fix: handle missing client tax id during migration
docs: update packaging notes
```

Reference related issues in the body when applicable (e.g. `Closes #123`).

## Pull requests

- Keep PRs focused and reasonably sized.
- Describe the problem, the approach, and any trade-offs.
- Include screenshots or rendered PDFs for UI/visual changes when possible.
- Ensure CI is green before requesting review.
- Be responsive to review feedback; force-push amended commits only when the
  branch is not yet shared.

## Reporting bugs

When reporting a bug, include:

- Ledger version (or commit hash)
- Operating system and version
- Steps to reproduce
- Expected vs. actual behavior
- Relevant logs or error messages
- For PDF issues, the generated PDF (if possible)

## License

By contributing, you agree that your contributions are licensed under the same
license as the project (GPL-3.0-only). See `LICENSE` for details.
