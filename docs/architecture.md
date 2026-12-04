# Architecture

Ledger is split into a domain layer and a presentation layer so the accounting
logic can be tested without a window.

```
src/
├── main.rs                   Binary entry point
├── lib.rs                    Crate root and application bootstrap
├── app/
│   ├── mod.rs                Application state, update loop, analytics
│   ├── types.rs              Screens, modals, filters, range presets
│   ├── forms.rs              Form state and validation
│   ├── message.rs            UI message definitions
│   ├── helpers.rs            Paths, exports, restore, CSV helpers
│   └── tests.rs              Pure helper and form tests
├── utils/
│   ├── mod.rs                Re-exports
│   ├── fs.rs                 Permissions, private and atomic writes
│   └── format.rs             Currency formatting
├── models/
│   ├── client.rs             Client record
│   ├── item.rs               Product/service catalog item
│   ├── expense.rs            Expense record
│   ├── payment.rs            Payment record
│   ├── invoice.rs            Invoice, line items, status, discounts
│   └── settings.rs           Company configuration
├── db/
│   ├── mod.rs                Connection, SQLCipher, audit, row parsing
│   ├── schema.rs             Schema definition and migrations
│   ├── invoice_status.rs     Invoice status lifecycle rules
│   ├── audit.rs              Append-only change history
│   ├── backup.rs             Snapshots, restore, JSON export
│   ├── recovery.rs           Recovery-key wrapping and validation
│   ├── clients.rs            Client CRUD, search, outstanding balance
│   ├── invoices.rs           Invoice CRUD with line items
│   ├── items.rs              Catalog CRUD and search
│   ├── expenses.rs           Expense CRUD and category aggregation
│   ├── payments.rs           Payment CRUD and invoice status updates
│   ├── reports.rs            P&L, outstanding, revenue, client statements
│   ├── settings.rs           Key-value settings store
│   └── tests.rs              Database integration tests
├── pdf/
│   ├── exporter.rs           Library-agnostic exporter interface
│   └── printpdf_exporter.rs  printpdf implementation
└── ui/
    ├── mod.rs                Screen dispatch, page shell, modals, toasts
    ├── theme.rs              Ink/amber theme, custom `prefs.toml`, and widget styles
    ├── widgets.rs            Reusable components
    ├── sidebar.rs            Navigation
    ├── modal.rs              Form, confirmation, and editor overlays
    ├── dashboard.rs          KPIs, revenue chart, recent activity
    ├── clients.rs            Client directory
    ├── invoices.rs           Invoice list and row actions
    ├── items.rs              Catalog
    ├── expenses.rs           Expense tracking
    ├── payments.rs           Payment history
    ├── reports.rs            Reports and CSV export
    ├── settings.rs           Company, backups, encryption
    └── unlock.rs             Passphrase screen

tests/
└── accounting_flow.rs        Public-API end-to-end checks
```

## Layers

| Layer | Responsibility |
|-------|----------------|
| `models` | Plain data structures and monetary rules |
| `db` | Persistence, migrations, backups, encryption, audit history |
| `pdf` | Invoice rendering behind a small exporter trait |
| `ui` | iced screens, widgets, theme, and input handling |

`app/mod.rs` owns the current screen, form state, database handle, and the
message handler that connects UI actions to the domain layer. Form validation
and filesystem/path helpers live in sibling modules so the update loop stays
focused on orchestration.

Invoice status transitions (`Draft`/`Sent`/`Overdue`/`Paid`/`Void`) are defined
in `db/invoice_status.rs` and applied by the invoice and payment repositories.

## Screens

| Screen | Purpose |
|--------|---------|
| Dashboard | KPIs, revenue trend, recent invoices, top clients |
| Invoices | Create, edit, pay, export, and delete invoices |
| Clients | Client directory and outstanding balances |
| Items & Services | Reusable catalog for invoice lines |
| Expenses | Expense records grouped by category |
| Payments | Payment history and recording |
| Reports | Profit and loss, outstanding invoices, client statements |
| Settings | Company details, currency, tax, data safety, encryption |

## Platform notes

Storage paths come from the `directories` crate. The database engine is bundled,
and PDF generation uses the standard PDF font set. iced renders through WGpu
(Vulkan on Linux, Metal on macOS, DX12 on Windows) with a CPU fallback. The Linux
release ships a launcher that resolves the GUI libraries on NixOS.
