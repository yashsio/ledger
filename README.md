# Ledger — Desktop Accounting & Invoicing

[![CI](https://github.com/yashsio/ledger/actions/workflows/ci.yml/badge.svg)](https://github.com/yashsio/ledger/actions/workflows/ci.yml)
[![Release](https://github.com/yashsio/ledger/actions/workflows/release.yml/badge.svg)](https://github.com/yashsio/ledger/actions/workflows/release.yml)

A professional desktop accounting application built in Rust with the [iced](https://iced.rs) GUI framework. SQLite storage, exact decimal money math, and PDF invoice export.

## Features

- **Dashboard** — Key metrics, a 12-month revenue chart, and recent activity at a glance
- **Clients** — Directory with contact info, outstanding balances, and search
- **Invoices** — Full CRUD with line items, catalog quick-add, status workflow (Draft → Sent → Paid/Overdue), partial payments, and PDF export
- **Items & Services** — Product/service catalog with pricing and tax rates
- **Expenses** — Track spending by category with vendors and date ranges
- **Reports** — Profit & Loss, expenses by category, outstanding invoices, and client statements with CSV export
- **Payment Recording** — Record partial/full payments with automatic invoice status updates
- **PDF Export** — Branded A4 invoices with a status badge, bill-to block, wrapped line items, totals, payments, multi-page pagination, and page numbers
- **Exact Decimals** — `rust_decimal` for precise monetary calculations
- **Data Safety** — Daily automatic snapshots, manual backups, one-click restore, and full JSON export
- **Encryption** — Optional SQLCipher encryption with a passphrase prompt and a one-time recovery key
- **Themes** — Light and dark (gruvbox-inspired) palettes, toggleable from the sidebar
- **Settings** — Company info, default currency, and tax defaults

## Architecture

```
src/
├── main.rs               # Binary entry point
├── lib.rs                # Crate root; runs the iced application
├── app.rs                # App state, messages, update logic, analytics
├── utils.rs              # Currency formatting and helpers
├── models/
│   ├── client.rs         # Client struct
│   ├── item.rs           # Product/service catalog item
│   ├── expense.rs        # Expense tracking
│   ├── payment.rs        # Payment records
│   ├── invoice.rs        # Invoice, InvoiceLine, InvoiceStatus, DiscountType
│   ├── settings.rs       # Company configuration
│   └── transaction.rs    # Legacy Transaction, Category (retained for DB compat)
├── db/
│   ├── mod.rs            # SQLite connection, schema migrations, SQLCipher
│   ├── audit.rs          # Append-only change history
│   ├── backup.rs         # Snapshots, restore, and JSON export
│   ├── recovery.rs       # Recovery-key wrapping and validation
│   ├── clients.rs        # Client CRUD + search + outstanding balance
│   ├── invoices.rs       # Invoice CRUD with nested line items
│   ├── items.rs          # Item catalog CRUD + search
│   ├── expenses.rs       # Expense CRUD + search + category aggregation
│   ├── payments.rs       # Payment CRUD with auto invoice status updates
│   ├── reports.rs        # P&L, outstanding invoices, revenue, client statements
│   └── settings.rs       # Key-value settings store
├── pdf/
│   ├── exporter.rs       # PdfExporter trait (library-agnostic interface)
│   └── printpdf_exporter.rs  # printpdf 0.8 implementation
└── ui/                   # iced presentation layer
    ├── mod.rs            # Screen dispatch, page wrapper, modals, toasts
    ├── theme.rs          # Gruvbox color palettes and widget styles
    ├── widgets.rs        # Reusable components and builders
    ├── sidebar.rs        # Navigation sidebar
    ├── modal.rs          # Form/confirm/payment/invoice-editor overlays
    ├── dashboard.rs      # KPIs, revenue chart, recent activity
    ├── clients.rs        # Client directory
    ├── invoices.rs       # Invoice list with row actions
    ├── items.rs          # Item catalog
    ├── expenses.rs       # Expense tracking
    ├── payments.rs       # Payment history
    ├── reports.rs        # P&L, outstanding, statements, CSV export
    ├── settings.rs       # Company info, backups, and encryption
    └── unlock.rs         # Passphrase screen for encrypted databases
```

## Screens

| Screen | Purpose |
|--------|---------|
| **Dashboard** | KPIs, revenue trend, recent invoices, top clients |
| **Invoices** | Create, edit, pay, export, and delete invoices |
| **Clients** | Client directory with outstanding balances |
| **Items & Services** | Reusable catalog for invoice line items |
| **Expenses** | Expense records grouped by category |
| **Payments** | Payment history and recording |
| **Reports** | P&L, outstanding, client statements, CSV export |
| **Settings** | Company info, currency, and tax defaults |

The app is fully mouse-driven: use the sidebar to navigate, buttons and inline row actions for editing, and the top-right buttons on each screen for the primary action.

## Database

Uses SQLite via `rusqlite`, compiled with `bundled-sqlcipher-vendored-openssl`. Databases are plaintext by default and can be encrypted with SQLCipher from **Settings → Encryption**. Stored at:

- **Linux/macOS:** `~/.local/share/ledger/ledger.db` on Linux, `~/Library/Application Support/com.ledger.Ledger/ledger.db` on macOS
- **Windows:** `%APPDATA%\ledger\Ledger\data\ledger.db`

### Data safety

- A snapshot is written once per day to `backups/` on launch and pruned to the 12 newest files.
- **Settings → Data safety → Back up now** creates a manual snapshot.
- **Restore backup…** validates the selected file with `PRAGMA integrity_check`, confirms that it is a Ledger database, then keeps a `pre-restore` snapshot before replacing the live file. WAL sidecars are removed so stale pages cannot be replayed.
- **Export JSON** writes a complete, human-readable copy of settings, clients, items, expenses, invoices, and payments to `exports/`.
- Every invoice and payment change is written to an append-only `audit_log` table in the same transaction as the change. Triggers reject `UPDATE` and `DELETE` on that table.

On Unix, the data directory and subdirectories are created with mode `0700`, and the database, WAL/SHM sidecars, PDFs, CSVs, snapshots, and exports are restricted to mode `0600`.

### Encryption

Encryption is opt-in. Set a passphrase of at least 8 characters under **Settings → Encryption**; the existing database is copied through SQLCipher's `sqlcipher_export`, verified, and swapped in. On the next launch Ledger shows a passphrase screen and opens nothing until the key is validated.

Enabling encryption also generates a **recovery key** — eight groups of eight hexadecimal characters, shown once. Ledger stores only an AES-256-GCM wrap of the passphrase in `recovery.key` (mode `0600`), never the recovery key itself. Save the printed key offline; it is the fallback if the passphrase is forgotten. The unlock screen has a **Use recovery key** option.

The recovery key works together with the `recovery.key` file in the data directory. If you move a database backup to another machine, copy that file too, or use the passphrase instead.

Changing the passphrase, or pressing **New recovery key**, rotates the recovery key and shows the replacement once; the previous recovery key stops working. The passphrase itself is never written to disk in plaintext, and snapshots created before encryption are re-encrypted during the migration. Backups made while unlocked inherit the same encryption, and JSON/CSV/PDF exports are intentionally plaintext once written, so store them accordingly.

If both the passphrase and the recovery key are lost, the database cannot be decrypted. Keep the recovery key somewhere separate from the database and its backups.

### Schema

```sql
-- Client directory
CREATE TABLE clients (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    email       TEXT NOT NULL DEFAULT '',
    phone       TEXT NOT NULL DEFAULT '',
    address     TEXT NOT NULL DEFAULT '',
    notes       TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL DEFAULT (date('now'))
);

-- Product/service catalog
CREATE TABLE items (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    unit_price  TEXT NOT NULL DEFAULT '0',
    tax_rate    TEXT NOT NULL DEFAULT '0',
    unit        TEXT NOT NULL DEFAULT 'unit',
    is_active   INTEGER NOT NULL DEFAULT 1
);

-- Invoices with status workflow
CREATE TABLE invoices (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    client_id       INTEGER REFERENCES clients(id) ON DELETE SET NULL,
    client_name     TEXT NOT NULL DEFAULT '',
    client_address  TEXT NOT NULL DEFAULT '',
    invoice_date    TEXT NOT NULL,
    due_date        TEXT NOT NULL DEFAULT '',
    invoice_number  TEXT NOT NULL UNIQUE,
    notes           TEXT NOT NULL DEFAULT '',
    currency        TEXT NOT NULL DEFAULT '$',
    discount_rate   TEXT NOT NULL DEFAULT '0',
    discount_type   TEXT NOT NULL DEFAULT '',
    tax_rate        TEXT NOT NULL DEFAULT '0',
    tax_name        TEXT NOT NULL DEFAULT 'Tax',
    status          TEXT NOT NULL DEFAULT 'Draft',
    amount_paid     TEXT NOT NULL DEFAULT '0',
    sub_total       TEXT NOT NULL DEFAULT '0',
    discount_amount TEXT NOT NULL DEFAULT '0',
    tax_amount      TEXT NOT NULL DEFAULT '0',
    grand_total     TEXT NOT NULL DEFAULT '0'
);

-- Invoice line items (linked to catalog items)
CREATE TABLE invoice_lines (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    invoice_id  INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
    item_id     INTEGER REFERENCES items(id) ON DELETE SET NULL,
    description TEXT NOT NULL,
    qty         TEXT NOT NULL,
    rate        TEXT NOT NULL,
    total       TEXT NOT NULL
);

-- Payment records with auto invoice status updates
CREATE TABLE payments (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    invoice_id  INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
    date        TEXT NOT NULL,
    amount      TEXT NOT NULL,
    method      TEXT NOT NULL DEFAULT 'Cash',
    reference   TEXT NOT NULL DEFAULT '',
    notes       TEXT NOT NULL DEFAULT ''
);

-- Expense tracking
CREATE TABLE expenses (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    date        TEXT NOT NULL,
    category    TEXT NOT NULL DEFAULT 'General',
    description TEXT NOT NULL,
    vendor      TEXT NOT NULL DEFAULT '',
    amount      TEXT NOT NULL,
    reference   TEXT NOT NULL DEFAULT '',
    notes       TEXT NOT NULL DEFAULT ''
);

-- Settings
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL DEFAULT ''
);

-- Append-only change history (invoice/payment create, update, delete)
CREATE TABLE audit_log (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    entity     TEXT NOT NULL,
    entity_id  INTEGER,
    action     TEXT NOT NULL,
    details    TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

## PDF Invoices

Generated invoices are print-ready A4 documents with:

- **Branded header** — Company name, address, and phone/email, with a clear `INVOICE` title and invoice number
- **Status badge** — Draft, Sent, Partially Paid, Paid, Overdue, or Void
- **Bill-to block** — Client name and address
- **Invoice details** — Invoice date, due date (or "On receipt"), and balance due
- **Line items table** — Description, quantity, rate, and amount, with automatic text wrapping and alternating row shading
- **Totals** — Subtotal, discount, tax, grand total, amount paid, and balance due
- **Notes & terms** — Payment instructions and terms from the invoice notes
- **Pagination** — Long invoices continue onto numbered pages with a repeated table header and footer

PDFs are saved to the data directory under `invoices/` as `{INVOICE_NUMBER}.pdf`.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `iced` 0.14 | GUI framework (WGpu GPU renderer with tiny-skia fallback, X11/Wayland) |
| `rusqlite` 0.32 | SQLite + SQLCipher (bundled, vendored OpenSSL) |
| `rust_decimal` 1.36 | Exact decimal arithmetic for money |
| `aes-gcm` 0.10 | Recovery-key wrapping (AES-256-GCM) |
| `printpdf` 0.8 | PDF generation |
| `chrono` | Date parsing and formatting |
| `thiserror` | Ergonomic error types |
| `directories` | XDG-compliant data paths |

## Development

```bash
cargo fmt --all -- --check     # Verify formatting
cargo clippy --all-targets -- -D warnings  # Lint
cargo test --all-targets       # Run tests
cargo check                    # Check without building
cargo build --release          # Optimized build
cargo run                      # Launch the app
```

## Prerequisites

### NixOS (recommended)

```bash
nix develop
```

The dev shell provides the Rust toolchain plus the system libraries the GUI
needs (X11/Wayland, xkbcommon, fontconfig/freetype, Vulkan/GL) via
`LD_LIBRARY_PATH`. The shell's Rust also ships the Windows and macOS targets,
so cross-checks work from inside it:

```bash
nix develop
cargo check --target x86_64-pc-windows-gnu   # Windows cross-check (mingw on PATH)
```

### Manual

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Also need: build-essential pkg-config (Linux) or xcode-select --install (macOS)
# On Linux you additionally need the X11/Wayland client libraries and fontconfig:
sudo apt-get update
sudo apt-get install -y --no-install-recommends \\
  pkg-config \\
  libxkbcommon-dev libxkbcommon-x11-dev \\
  libwayland-dev libx11-dev \\
  libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \\
  libxcursor-dev libxi-dev libxrandr-dev \\
  libfontconfig1-dev libfreetype6-dev \\
  libvulkan-dev libgl1-mesa-dev libegl1-mesa-dev
```

If `cargo run` then fails with an `XKBNotFound` / `EGL` panic, you are
missing the system libraries above (or running outside a GPU-capable
session). On a headless/remote box, either run under `nix develop` (which
supplies them via `LD_LIBRARY_PATH`) or force the software renderer with
`WGPU_BACKEND=vulkan` (or build/use the tiny-skia-only configuration).

## Cross-platform

Ledger is written to be portable. The app code has no `cfg(target_os)` branches
or hard-coded paths — storage lives in the platform data directory via the
`directories` crate, PDFs use the standard PDF font set, and the SQLite engine
is bundled. Iced renders via WGpu (Vulkan on Linux, Metal on macOS, DX12 on
Windows) with automatic tiny-skia CPU fallback.

CI builds the release binary on Linux x86_64, Windows x86_64, macOS arm64, and
macOS x86_64. The Linux and Windows builds are verified on every push; macOS
builds run natively on GitHub's macOS 15 arm64 and Intel runners.

## CI and Releases

Every push to `main` and every pull request runs the [CI workflow](.github/workflows/ci.yml):
formatting, Clippy with warnings denied, tests, and release builds for all four
supported targets.

Releases are tag-driven. The tag must match the version in `Cargo.toml`:

```bash
# Bump [package].version in Cargo.toml first, then:
git tag v0.2.1
git push origin v0.2.1
```

The [release workflow](.github/workflows/release.yml) validates the tag, builds
and packages:

| Platform | Artifact |
|----------|----------|
| Linux x86_64 | `ledger-<version>-linux-x86_64.tar.gz` |
| Windows x86_64 | `ledger-<version>-windows-x86_64.zip` |
| macOS arm64 | `ledger-<version>-macos-arm64.dmg` and `.zip` |
| macOS x86_64 | `ledger-<version>-macos-x86_64.dmg` and `.zip` |

All artifacts are published to a GitHub Release with a combined
`SHA256SUMS.txt`. You can also run the workflow manually from the Actions tab
with an existing tag.

### Verifying releases without code signing

Code-signing certificates cost money, so release artifacts stay **unsigned**.
That is fine for most users as long as integrity is verifiable. Every release
includes:

- a per-artifact `.sha256` checksum,
- a combined `SHA256SUMS.txt`,
- a **GitHub build provenance attestation** generated by the release workflow.

Verify an artifact before running it:

```bash
sha256sum -c ledger-<version>-linux-x86_64.tar.gz.sha256
gh attestation verify ledger-<version>-linux-x86_64.tar.gz \
  --repo yashsio/ledger
```

Build provenance attestations require the repository to be public (or a GitHub
Enterprise plan that supports attestations).

On Windows, use `Get-FileHash` or `certutil -hashfile <file> SHA256` and compare
it with the published checksum. The `gh attestation verify` command works on
macOS, Linux, and Windows and proves the file was built by this repository’s
release workflow from a specific commit.

#### First-run prompts (expected for unsigned builds)

- **macOS:** right-click `Ledger.app` → **Open** → **Open** again. If the app
  was downloaded with a quarantine flag, you can also run:
  ```bash
  xattr -d com.apple.quarantine /Applications/Ledger.app
  ```
- **Windows:** SmartScreen may say “Windows protected your PC”. Choose
  **More info → Run anyway**. Verify the checksum/provenance first.
- **Linux:** no OS-level prompt; verify the checksum or signature as above.

#### If you later obtain certificates

The workflow already supports optional signing, but it stays inert while the
secrets are absent:

- `APPLE_CERTIFICATE_P12`, `APPLE_CERTIFICATE_PASSWORD`,
  `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD`
  enable macOS signing, notarization, and stapling.
- `WINDOWS_CERTIFICATE_PFX`, `WINDOWS_CERTIFICATE_PASSWORD` enable Windows
  Authenticode signing via `signtool`.

No code changes are needed — just add the secrets under **Settings → Secrets
and variables → Actions**.

## Packaging

### Linux — release tarball

```bash
./packaging/linux/package.sh
# -> dist/ledger-<version>-<target>.tar.gz
# -> dist/ledger-<version>-<target>.tar.gz.sha256
```

The tarball contains a `ledger` launcher, the `ledger-bin` application, README,
LICENSE, desktop entry, SVG/PNG icons, and an `install.sh` that installs into
`~/.local` (or `$PREFIX`):

```bash
tar xzf ledger-<version>-x86_64-unknown-linux-gnu.tar.gz
cd ledger-<version>-x86_64-unknown-linux-gnu
./install.sh
```

Run `./ledger`, not `./ledger-bin`. The launcher is what makes the prebuilt
binary start on NixOS by adding the GUI libraries from the Nix store to the
loader path. `install.sh` installs both files.

### Troubleshooting a Linux release that does not start

Ledger's windowing stack loads `libwayland-client` and `libxkbcommon` when it
starts. A generic tarball built on Ubuntu cannot find them on NixOS, where
packages live in the Nix store instead of `/usr/lib`. That is the cause of the
`XKBNotFound` panic (or `NoWaylandLib`).

- **NixOS:** run `./ledger` from the tarball (the launcher adds the store
  libraries), or install the flake directly:
  ```bash
  nix run github:yashsio/ledger
  nix profile install github:yashsio/ledger
  ```
  Running `./ledger-bin` directly skips that detection and will fail unless the
  libraries are already on your loader path. For a raw binary without the
  launcher, enable `programs.nix-ld.enable = true;` and add `libxkbcommon` and
  `wayland` to `programs.nix-ld.libraries`.
- **Debian/Ubuntu:** `sudo apt install libxkbcommon0 libwayland-client0`
- **Fedora:** `sudo dnf install libxkbcommon wayland`
- **Arch:** `sudo pacman -S libxkbcommon wayland`
- **Older distributions:** the prebuilt binary needs glibc 2.35 or newer (the
  `ubuntu-22.04` baseline). Build from source instead with
  `nix develop && cargo build --release`, or use the flake.

If a required library is missing, Ledger now prints these instructions instead
of only the raw winit panic.

### Linux — Nix package, launcher, and icons

```bash
nix build .#packages.x86_64-linux.default   # -> ./result
nix run .                                   # run the packaged app
nix flake check                             # builds package + Windows cross-check
```

The package installs `result/bin/ledger` (wrapped with the GUI libs on
`LD_LIBRARY_PATH`), a `.desktop` entry in `share/applications/`, and both SVG
and 256×256 PNG icons under `share/icons/hicolor/`. Point your desktop at
`result/share/applications/com.ledger.Ledger.desktop` or copy it (and the icons)
to your user's `~/.local/share/` equivalents.

### Windows — portable ZIP

On Windows (with Rust + MSVC or MinGW):

```bash
pwsh -File packaging/windows/package.ps1
# -> dist/ledger-<version>-<target>.zip  (ledger.exe + README.txt + LICENSE + icon)
# -> dist/ledger-<version>-<target>.zip.sha256
```

### macOS — .app bundle, DMG, and ZIP

On a Mac with Xcode CLT installed:

```bash
./packaging/macos/make_app.sh                       # native arch .app
./packaging/macos/make_app.sh --dmg --zip           # also produce DMG + ZIP
./packaging/macos/make_app.sh --target x86_64-apple-darwin --dmg
# -> dist/Ledger.app, dist/Ledger-<version>-<arch>.dmg/.zip
```

### Assets

- `packaging/ledger.svg` — gruvbox app icon (source)
- `packaging/ledger-1024.png` — 1024×1024 source for macOS icon generation
- `packaging/ledger-256.png` — Linux hicolor icon
- `packaging/ledger.ico` — Windows shortcut icon
- `packaging/ledger.desktop` — Linux launcher entry
- `packaging/linux/package.sh` — Linux tarball packager
- `packaging/linux/install.sh` — per-user Linux installer
- `packaging/windows/package.ps1` — Windows zip packager
- `packaging/macos/make_app.sh` — macOS .app/DMG/ZIP bundler
