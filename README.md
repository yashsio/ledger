<p align="center">
  <img src="https://raw.githubusercontent.com/yashsio/ledger/main/packaging/ledger.svg" width="88" alt="Ledger icon">
</p>

<h1 align="center">Ledger</h1>

<p align="center">
  Small-business accounting that stays on your computer.
</p>

<p align="center">
  <a href="https://github.com/yashsio/ledger/actions/workflows/ci.yml"><img src="https://github.com/yashsio/ledger/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/yashsio/ledger/actions/workflows/release.yml"><img src="https://github.com/yashsio/ledger/actions/workflows/release.yml/badge.svg" alt="Release"></a>
</p>

Ledger is a native desktop app for invoices, clients, expenses, and payments.
It runs offline, stores everything in a local SQLite database, and produces
print-ready PDFs. No account, no server, no browser tab.

Built in Rust with [iced](https://iced.rs).

## What you get

- **Invoices without the busywork.** Line items, catalog quick-add, discounts,
  tax, partial payments, and statuses that update themselves.
- **A clear view of the business.** Outstanding balances, profit and loss,
  expenses by category, and client statements.
- **Print-ready PDFs.** Branded A4 invoices with logo, tax IDs, payment details,
  QR code, watermark, and multi-page pagination.
- **Data that stays yours.** Local-only storage, daily backups, validated
  restore, an append-only audit trail, and optional SQLCipher encryption.
- **A proper desktop app.** Native window, light and dark themes, keyboard-
  friendly forms, and no network dependency.

## Install

Download the latest package from
[Releases](https://github.com/yashsio/ledger/releases).

| Platform | Package |
|----------|---------|
| Linux x86_64 | `ledger-<version>-x86_64.AppImage` (recommended) |
| Linux x86_64 | `ledger-<version>-linux-x86_64.tar.gz` |
| Windows x86_64 | `ledger-<version>-windows-x86_64.zip` |
| macOS arm64 | `ledger-<version>-macos-arm64.dmg` |
| macOS x86_64 | `ledger-<version>-macos-x86_64.dmg` |

**Linux**

```bash
chmod +x ledger-<version>-x86_64.AppImage
./ledger-<version>-x86_64.AppImage
```

**macOS:** open the DMG and drag Ledger to Applications. Unsigned builds need
right-click → Open on first launch.

**Windows:** extract the ZIP and run `ledger.exe`. If SmartScreen appears,
choose **More info → Run anyway**.

**NixOS**

```bash
nix run github:yashsio/ledger
# or
nix profile install github:yashsio/ledger
```

The AppImage bundles its own GUI runtime libraries. On other Linux systems,
install `libxkbcommon` and `libwayland-client` if Ledger reports them missing.

## Quick start

1. Open **Settings** and enter your company details, currency, and default tax rate.
2. Add clients and a few catalog items.
3. Create an invoice, add line items, and export the PDF.
4. Record payments as they arrive. Balances and statuses take care of themselves.

## Data and security

Everything stays on the local machine. Daily snapshots are pruned to the twelve
newest, restores are validated before they touch the live database, and
encryption can be enabled later from **Settings → Encryption**.

On Unix, data files are created with owner-only permissions. If you enable
encryption, keep the recovery key somewhere separate from the database and its
backups — losing both the passphrase and the key makes the data unrecoverable.

See [docs/database.md](docs/database.md) for storage locations, schema, backup,
and encryption details.

## Build from source

With Nix:

```bash
nix develop
cargo build --release
```

Otherwise install a stable Rust toolchain and the platform dependencies, then:

```bash
cargo build --release
cargo run --release
```

<details>
<summary>Linux build dependencies (Debian/Ubuntu)</summary>

```bash
sudo apt-get install -y pkg-config \
  libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libx11-dev \
  libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxcursor-dev libxi-dev libxrandr-dev \
  libfontconfig1-dev libfreetype6-dev \
  libvulkan-dev libgl1-mesa-dev libegl1-mesa-dev
```

</details>

On macOS, install the Xcode command-line tools. On Windows, use the MSVC
toolchain with the Visual Studio C++ build tools.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

CI runs these checks on every push and pull request.

## Documentation

- [Architecture](docs/architecture.md) — module map and layers
- [Database](docs/database.md) — storage, schema, backups, encryption
- [Contributing](CONTRIBUTING.md)
- [License](LICENSE) — GPL-3.0-only

## Releases

Releases are tag-driven, and the tag must match `Cargo.toml`:

```bash
git tag v0.3.0
git push origin v0.3.0
```

Each release publishes checksums and build provenance attestations where the
repository configuration allows them.
