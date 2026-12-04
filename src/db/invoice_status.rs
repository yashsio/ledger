//! Invoice status lifecycle rules.
//!
//! Keeping these transitions in one place makes the interaction between
//! payments, edits, and overdue marking explicit and testable.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::models::InvoiceStatus;

/// The status to remember before an invoice becomes fully paid.
///
/// `Paid` and `Void` are not useful workflow states to restore, so they are
/// skipped. A later payment keeps the original remembered status.
pub fn status_before_paid(current: InvoiceStatus) -> Option<InvoiceStatus> {
    match current {
        InvoiceStatus::Draft | InvoiceStatus::Sent | InvoiceStatus::Overdue => Some(current),
        InvoiceStatus::Paid | InvoiceStatus::Void => None,
    }
}

/// Status to restore after a payment is removed and the invoice is no longer
/// fully paid. `previous` is the stored `status_before_paid` value.
pub fn status_after_payment_removed(
    current: InvoiceStatus,
    previous: &str,
    paid: Decimal,
    total: Decimal,
    due_date: Option<NaiveDate>,
    today: NaiveDate,
) -> Option<InvoiceStatus> {
    if current != InvoiceStatus::Paid || paid >= total {
        return None;
    }
    Some(match previous {
        "Draft" => InvoiceStatus::Draft,
        "Sent" => InvoiceStatus::Sent,
        "Overdue" => InvoiceStatus::Overdue,
        // Older databases, or an invoice marked Paid by hand, have no
        // remembered state. Fall back to the due date.
        _ => {
            if due_date.is_some_and(|due| due < today) {
                InvoiceStatus::Overdue
            } else {
                InvoiceStatus::Sent
            }
        }
    })
}

/// Status to store after editing an invoice. A paid invoice whose total now
/// exceeds its recorded payments must reopen so outstanding reports see it.
pub fn status_after_edit(
    current: InvoiceStatus,
    amount_paid: Decimal,
    total: Decimal,
    due_date: Option<NaiveDate>,
    today: NaiveDate,
) -> InvoiceStatus {
    if current == InvoiceStatus::Paid && amount_paid < total {
        if due_date.is_some_and(|due| due < today) {
            InvoiceStatus::Overdue
        } else {
            InvoiceStatus::Sent
        }
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn date(value: &str) -> NaiveDate {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn remembers_only_workflow_states() {
        assert_eq!(
            status_before_paid(InvoiceStatus::Sent),
            Some(InvoiceStatus::Sent)
        );
        assert_eq!(
            status_before_paid(InvoiceStatus::Overdue),
            Some(InvoiceStatus::Overdue)
        );
        assert_eq!(status_before_paid(InvoiceStatus::Paid), None);
        assert_eq!(status_before_paid(InvoiceStatus::Void), None);
    }

    #[test]
    fn removal_restores_remembered_status() {
        let today = date("2026-01-31");
        assert_eq!(
            status_after_payment_removed(
                InvoiceStatus::Paid,
                "Overdue",
                dec!(40),
                dec!(100),
                None,
                today,
            ),
            Some(InvoiceStatus::Overdue)
        );
        assert_eq!(
            status_after_payment_removed(
                InvoiceStatus::Paid,
                "",
                dec!(40),
                dec!(100),
                Some(date("2026-01-01")),
                today,
            ),
            Some(InvoiceStatus::Overdue)
        );
        assert_eq!(
            status_after_payment_removed(
                InvoiceStatus::Paid,
                "",
                dec!(40),
                dec!(100),
                Some(date("2026-02-01")),
                today,
            ),
            Some(InvoiceStatus::Sent)
        );
        assert_eq!(
            status_after_payment_removed(
                InvoiceStatus::Paid,
                "Sent",
                dec!(100),
                dec!(100),
                None,
                today,
            ),
            None
        );
        assert_eq!(
            status_after_payment_removed(
                InvoiceStatus::Sent,
                "Draft",
                dec!(40),
                dec!(100),
                None,
                today,
            ),
            None
        );
    }

    #[test]
    fn editing_underpaid_invoice_reopens_it() {
        let today = date("2026-01-31");
        assert_eq!(
            status_after_edit(
                InvoiceStatus::Paid,
                dec!(40),
                dec!(100),
                Some(date("2026-01-01")),
                today,
            ),
            InvoiceStatus::Overdue
        );
        assert_eq!(
            status_after_edit(
                InvoiceStatus::Paid,
                dec!(40),
                dec!(100),
                Some(date("2026-02-01")),
                today,
            ),
            InvoiceStatus::Sent
        );
        assert_eq!(
            status_after_edit(
                InvoiceStatus::Paid,
                dec!(100),
                dec!(100),
                Some(date("2026-01-01")),
                today,
            ),
            InvoiceStatus::Paid
        );
    }
}
