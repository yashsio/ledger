# Ledger — Desktop Accounting & Invoicing

A professional desktop accounting application built in Rust with the [iced](https://iced.rs) GUI framework. SQLite storage, exact decimal money math, and PDF invoice export.

## Features

- **Dashboard** — Key metrics, a 12-month revenue chart, and recent activity at a glance
- **Clients** — Directory with contact info, outstanding balances, and search
- **Invoices** — Full CRUD with line items, catalog quick-add, status workflow (Draft → Sent → Paid/Overdue), partial payments, and PDF export
- **Items & Services** — Product/service catalog with pricing and tax rates
- **Expenses** — Track spending by category with vendors and date ranges
- **Reports** — Profit & Loss, expenses by category, outstanding invoices, and client statements with CSV export
- **Payment Recording** — Record partial/full payments with automatic invoice status updates
- **PDF Export** — Professional A4 invoices with tables and formatted totals
- **Exact Decimals** — `rust_decimal` for precise monetary calculations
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
│   ├── mod.rs            # SQLite connection and schema migrations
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
    └── settings.rs       # Company info and defaults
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

Uses SQLite via `rusqlite` with the `bundled` feature. Stored at:

- **Linux/macOS:** `~/.local/share/ledger/ledger.db`
- **Windows:** `%APPDATA%\ledger\data\ledger.db`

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
```

## PDF Invoices

Generated invoices include:

- **Header** — Company name, address, phone/email
- **Title** — "INVOICE"
- **Client info** — "BILL TO" section
- **Dates** — Invoice date and optional due date
- **Line items table** — Description, quantity, rate, total
- **Totals** — Subtotal, discount, tax, grand total
- **Notes** — Optional payment terms
- **Footer** — "Thank you for your business!"

PDFs are saved to the data directory under `invoices/` as `{INVOICE_NUMBER}.pdf`.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `iced` 0.14 | GUI framework (WGpu GPU renderer with tiny-skia fallback, X11/Wayland) |
| `rusqlite` 0.32 | SQLite database (bundled) |
| `rust_decimal` 1.36 | Exact decimal arithmetic for money |
| `printpdf` 0.8 | PDF generation |
| `chrono` | Date parsing and formatting |
| `thiserror` | Ergonomic error types |
| `directories` | XDG-compliant data paths |

## Development

```bash
cargo test       # Run tests
cargo clippy     # Lint
cargo fmt        # Format
cargo check      # Check without building
cargo build --release  # Optimized build
cargo run        # Launch the app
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
# On Linux you additionally need X11/Wayland client libraries and fontconfig.
```

## Cross-platform

Ledger is written to be portable. The app code has no `cfg(target_os)` branches
or hard-coded paths — storage lives in the platform data directory via the
`directories` crate, PDFs use embedded fonts, and the SQLite engine is bundled.
Iced renders via WGpu (Vulkan on Linux, Metal on macOS, DX12 on Windows) with
automatic tiny-skia CPU fallback.

Fully verified here: **Linux (NixOS)** and a **Windows cross-check**
(x86_64-pc-windows-gnu, including the bundled sqlite C via MinGW) run as part of
`nix flake check`. macOS compiles the entire Rust layer cross-target; the
bundled sqlite C step requires the Apple toolchain/SDK, so building on macOS is
the intended path for that platform.

## Packaging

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

On Windows (with Rust + MinGW, or from the Nix dev shell):

```bash
pwsh -File packaging/windows/package.ps1
# -> dist/ledger-windows.zip  (ledger.exe + README.txt)
```

### macOS — .app bundle

On a Mac with Xcode CLT installed:

```bash
./packaging/macos/make_app.sh          # native arch .app
./packaging/macos/make_app.sh --dmg    # also produce a DMG
# -> dist/Ledger.app
```

### Assets

- `packaging/ledger.svg` — gruvbox app icon (source)
- `packaging/ledger.desktop` — Linux launcher entry
- `packaging/windows/package.ps1` — Windows zip packager
- `packaging/macos/make_app.sh` — macOS .app bundler