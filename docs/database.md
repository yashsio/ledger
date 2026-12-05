# Database

Ledger uses SQLite through `rusqlite`, compiled with
`bundled-sqlcipher-vendored-openssl`. Databases are plaintext by default and can
be encrypted from **Settings → Encryption**.

## Storage locations

| Platform | Path |
|----------|------|
| Linux | `~/.local/share/ledger/ledger.db` |
| macOS | `~/Library/Application Support/com.ledger.Ledger/ledger.db` |
| Windows | `%APPDATA%\ledger\Ledger\data\ledger.db` |

Backups are written to `backups/`, JSON exports to `exports/`, and invoice PDFs
to `invoices/` below the same data directory.

## Schema

```sql
-- Client directory
CREATE TABLE clients (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    email       TEXT NOT NULL DEFAULT '',
    phone       TEXT NOT NULL DEFAULT '',
    address     TEXT NOT NULL DEFAULT '',
    tax_id      TEXT NOT NULL DEFAULT '',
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
    client_tax_id   TEXT NOT NULL DEFAULT '',
    reference       TEXT NOT NULL DEFAULT '',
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
    status_before_paid TEXT NOT NULL DEFAULT '',
    amount_paid     TEXT NOT NULL DEFAULT '0',
    sub_total       TEXT NOT NULL DEFAULT '0',
    discount_amount TEXT NOT NULL DEFAULT '0',
    tax_amount      TEXT NOT NULL DEFAULT '0',
    grand_total     TEXT NOT NULL DEFAULT '0'
);

-- Invoice line items, optionally linked to catalog items
CREATE TABLE invoice_lines (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    invoice_id  INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
    item_id     INTEGER REFERENCES items(id) ON DELETE SET NULL,
    description TEXT NOT NULL,
    qty         TEXT NOT NULL,
    rate        TEXT NOT NULL,
    total       TEXT NOT NULL
);

-- Payment records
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

-- Key-value settings
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL DEFAULT ''
);

-- Append-only change history
CREATE TABLE audit_log (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    entity     TEXT NOT NULL,
    entity_id  INTEGER,
    action     TEXT NOT NULL,
    details    TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

Monetary and quantity columns are stored as decimal strings so values survive
round trips without floating-point drift.

## Schema versioning

The schema version is stored in `PRAGMA user_version`. Migrations run on open,
and the current version is `3`. A database with a newer version than the running
build is refused rather than opened with older code, both at startup and when
validating a file for restore.

## Audit log

Invoice and payment creates, updates, and deletes write an `audit_log` row in
the same transaction as the change. Database triggers reject `UPDATE` and
`DELETE` on `audit_log`, so the history cannot be rewritten through the normal
connection.

## Backups and restore

A snapshot is written once per day and pruned to the twelve newest files.
Manual snapshots, JSON export, and restore are available under
**Settings → Data safety**.

Restore performs these steps:

1. Refuse the live database path itself as a restore source.
2. Validate the selected file read-only: `PRAGMA integrity_check`, schema
   version, and the presence of Ledger tables.
3. Write a `pre-restore` snapshot of the live database.
4. Copy the selected file into the data directory so the chosen backup is not
   consumed, and remove stale `-wal` and `-shm` sidecars.
5. Move the live file aside, install the staged copy, and reopen it with the
   current key, if encryption is enabled.
6. If the replacement cannot be opened, put the original file back and report
   the error. The previous file is only deleted after a successful open.

## Encryption

Encryption uses SQLCipher. When enabled, the plaintext database is exported with
`sqlcipher_export`, verified, and swapped in. The passphrase is held in
zeroizing memory for the session and is never written to disk. Existing
plaintext snapshots are re-encrypted during the migration; any snapshot that
cannot be rewritten is reported to the user instead of failing silently.

Changing the passphrase exports and verifies a new encrypted copy, prepares the
new recovery file first, then swaps the database and snapshots. A failure before
the swap leaves the old passphrase and recovery file valid.

A recovery key protects against a forgotten passphrase. Ledger stores an
AES-256-GCM wrap of the passphrase in `recovery.key` (mode `0600`) and shows the
recovery key once. The recovery key and `recovery.key` are both required to
unlock; neither is stored in the database. Losing both the passphrase and the
recovery key makes the data unrecoverable.

On Unix, the data directory and its subdirectories use mode `0700`, and
database files, sidecars, PDFs, CSVs, snapshots, and exports use mode `0600`.
