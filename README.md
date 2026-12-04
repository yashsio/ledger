<p align="center">
  <img src="https://raw.githubusercontent.com/yashsio/ledger/main/packaging/ledger.svg" width="88" alt="Ledger icon">
</p>

<h1 align="center">Ledger</h1>

<p align="center">
  Desktop accounting and invoicing for small businesses.
</p>

<p align="center">
  <a href="https://github.com/yashsio/ledger/actions/workflows/ci.yml"><img src="https://github.com/yashsio/ledger/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/yashsio/ledger/actions/workflows/release.yml"><img src="https://github.com/yashsio/ledger/actions/workflows/release.yml/badge.svg" alt="Release"></a>
</p>

Ledger is a native desktop application for managing clients, invoices, expenses,
and payments. It runs entirely offline, stores data in a local SQLite database,
and produces print-ready PDF invoices. It is written in Rust with the
[iced](https://iced.rs) GUI framework.

## Features

**Invoicing**
- Create and edit invoices with line items, catalog quick-add, discounts, and tax.
- Move invoices through Draft, Sent, Paid, Overdue, and Void states.
- Record partial or full payments; balances and status update automatically.
- Export branded A4 PDFs with logo, tax IDs, payment details, reference/PO,
  optional watermark, QR code, and multi-page pagination.

**Clients and catalog**
- Client directory with contact details, notes, and outstanding balances.
- Reusable products and services with pricing, unit, and tax rate.
- Search clients and catalog items.

**Expenses and reporting**
- Track expenses by category, vendor, and date.
- Profit and loss, expenses by category, outstanding invoices, and client statements.
- Export reports to CSV.

**Data and security**
- Daily automatic backups, manual snapshots, validated restore, and JSON export.
- Append-only audit trail for invoice and payment changes.
- Optional SQLCipher encryption with a one-time recovery key.
- Data files restricted to the current user on Unix.

**Interface**
- Light and dark themes.
- Native window; no browser, server, or account required.

## Installation

### Prebuilt releases

Download the latest package for your platform from
[Releases](https://github.com/yashsio/ledger/releases).

| Platform | Package |
|----------|---------|
| Linux x86_64 | `ledger-<version>-x86_64.AppImage` (recommended) |
| Linux x86_64 | `ledger-<version>-linux-x86_64.tar.gz` (optional) |
| Windows x86_64 | `ledger-<version>-windows-x86_64.zip` |
| macOS arm64 | `ledger-<version>-macos-arm64.dmg` |
| macOS x86_64 | `ledger-<version>-macos-x86_64.dmg` |

**Linux**

The AppImage is the recommended package. It bundles the application and its
runtime libraries, so it runs on most x86_64 desktops without installation:

```bash
chmod +x ledger-<version>-x86_64.AppImage
./ledger-<version>-x86_64.AppImage
```

Optional tarball, for users who prefer a system-wide install:

```bash
tar xzf ledger-<version>-linux-x86_64.tar.gz
cd ledger-<version>-linux-x86_64
./install.sh
ledger
```

`install.sh` installs the launcher, application, desktop entry, and icons under
`~/.local` by default. Set `PREFIX` to install elsewhere. Start the application
with `ledger`; the packaged launcher resolves runtime libraries on NixOS.

**macOS**

Open the DMG and drag Ledger to Applications. Unsigned builds require
right-click → Open on first launch.

**Windows**

Extract the ZIP and run `ledger.exe`. If SmartScreen appears, choose
**More info → Run anyway**.

### NixOS

```bash
nix run github:yashsio/ledger
# or
nix profile install github:yashsio/ledger
```

The flake package wraps the binary with the required GUI libraries and keyboard
data. The AppImage also runs with `--appimage-extract-and-run` or under
`appimage-run`.

### Linux runtime libraries

The application loads `libxkbcommon` and `libwayland-client` at runtime. Most
desktop installations provide them. If Ledger reports a missing library,
install the packages for your distribution:

| Distribution | Command |
|--------------|---------|
| Debian/Ubuntu | `sudo apt install libxkbcommon0 libwayland-client0` |
| Fedora | `sudo dnf install libxkbcommon wayland` |
| Arch | `sudo pacman -S libxkbcommon wayland` |

The AppImage includes its own copy of `libxkbcommon` and `libwayland-client`, so
it does not need them installed separately. On NixOS, use the flake or the
AppImage. The prebuilt binary targets glibc 2.35 or newer; older distributions
should build from source.

## Getting started

1. Open **Settings** and enter your company details, currency, and default tax rate.
2. Add clients and catalog items.
3. Create an invoice, add line items, and export the PDF.
4. Record payments as they arrive. Invoice status and balance update automatically.

## Data and security

Ledger runs offline and keeps all data on the local machine.

| Platform | Database location |
|----------|-------------------|
| Linux | `~/.local/share/ledger/ledger.db` |
| macOS | `~/Library/Application Support/com.ledger.Ledger/ledger.db` |
| Windows | `%APPDATA%\ledger\Ledger\data\ledger.db` |

### Backups

- A snapshot is written once per day and pruned to the twelve newest files.
- **Settings → Data safety** provides manual backup, restore, and JSON export.
- Restore validates the file with `PRAGMA integrity_check` and keeps a
  pre-restore snapshot of the live database.

### Encryption

Encryption is optional. Set a passphrase under **Settings → Encryption**; the
existing database is migrated in place and the passphrase is required on every
launch. Enabling encryption also creates a one-time recovery key. Store it
separately from the database and its backups. If both the passphrase and the
recovery key are lost, the database cannot be recovered.

See [docs/database.md](https://github.com/yashsio/ledger/blob/main/docs/database.md)
for storage, schema, audit, backup, and encryption details.

## Building from source

### Nix

```bash
nix develop
cargo build --release
```

### Manual

Install a stable Rust toolchain, then the platform dependencies.

**Ubuntu/Debian**

```bash
sudo apt-get install -y pkg-config \
  libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libx11-dev \
  libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxcursor-dev libxi-dev libxrandr-dev \
  libfontconfig1-dev libfreetype6-dev \
  libvulkan-dev libgl1-mesa-dev libegl1-mesa-dev
```

**macOS**

```bash
xcode-select --install
```

**Windows**

Install the Visual Studio C++ build tools and use the MSVC toolchain.

Then build and run:

```bash
cargo build --release
cargo run --release
```

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

CI runs these checks on every push and pull request, and builds release
artifacts for Linux x86_64, Windows x86_64, macOS arm64, and macOS x86_64.

## Project structure

| Path | Contents |
|------|----------|
| `src/models` | Domain records |
| `src/db` | Persistence, migrations, backups, encryption |
| `src/pdf` | Invoice rendering |
| `src/ui` | iced screens, widgets, and theme |
| `src/app` | Application state, messages, forms, and helpers |
| `tests/` | End-to-end public-API tests |
| `packaging/` | Platform packaging scripts |
| `docs/` | Architecture and database reference |

See
[docs/architecture.md](https://github.com/yashsio/ledger/blob/main/docs/architecture.md)
for the module map and screen reference.

## Releases

Releases are tag-driven, and the tag must match the version in `Cargo.toml`:

```bash
git tag v0.2.1
git push origin v0.2.1
```

The release workflow builds and publishes:

| Platform | Artifact |
|----------|----------|
| Linux x86_64 | `ledger-<version>-x86_64.AppImage` (primary) and `ledger-<version>-linux-x86_64.tar.gz` |
| Windows x86_64 | `ledger-<version>-windows-x86_64.zip` |
| macOS arm64 | `ledger-<version>-macos-arm64.dmg` and `.zip` |
| macOS x86_64 | `ledger-<version>-macos-x86_64.dmg` and `.zip` |

Each release includes per-artifact `.sha256` files, a combined `SHA256SUMS.txt`,
and GitHub build provenance attestations.

```bash
sha256sum -c ledger-<version>-linux-x86_64.tar.gz.sha256
gh attestation verify ledger-<version>-linux-x86_64.tar.gz --repo yashsio/ledger
```

Provenance attestations require a public repository or a GitHub Enterprise plan
that supports them. Code signing is optional: macOS signing and notarization and
Windows Authenticode activate when the corresponding repository secrets are set.
Without them, artifacts are unsigned.

Packaging scripts are available for each platform under
[`packaging/`](https://github.com/yashsio/ledger/tree/main/packaging).

## Contributing

Issues and pull requests are welcome. See
[CONTRIBUTING.md](https://github.com/yashsio/ledger/blob/main/CONTRIBUTING.md) for
the development workflow and coding guidelines.

## License

Ledger is released under the GNU General Public License v3.0 only. See
[LICENSE](LICENSE).
