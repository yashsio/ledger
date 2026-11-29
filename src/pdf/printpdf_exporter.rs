use std::path::Path;

use printpdf::*;
use rust_decimal::Decimal;

use super::exporter::{PdfExporter, PdfResult};
use crate::models::{DiscountType, Invoice, InvoiceLine, InvoiceStatus, Settings};
use crate::utils::format_currency;

pub struct PrintPdfExporter;

impl PdfExporter for PrintPdfExporter {
    fn export_invoice(
        &self,
        invoice: &Invoice,
        settings: &Settings,
        output_path: &Path,
    ) -> PdfResult<()> {
        let pages = layout_pages(invoice, settings);
        let mut doc = PdfDocument::new(&invoice.invoice_number);
        doc.metadata.info.document_title = format!("Invoice {}", invoice.invoice_number);
        doc.metadata.info.author = settings.company_name.clone();
        doc.metadata.info.subject = format!(
            "Invoice {} for {}",
            invoice.invoice_number,
            if invoice.client_name.trim().is_empty() {
                "customer"
            } else {
                invoice.client_name.trim()
            }
        );
        doc.metadata.info.creator = "Ledger".to_string();
        doc.metadata.info.producer = "Ledger".to_string();

        for ops in pages {
            doc.pages
                .push(PdfPage::new(Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), ops));
        }

        let dir = output_path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;

        let mut warnings = Vec::new();
        let mut file = std::fs::File::create(output_path)?;
        doc.save_writer(&mut file, &PdfSaveOptions::default(), &mut warnings);
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Page geometry and palette
// ---------------------------------------------------------------------------

const PAGE_WIDTH: f32 = 210.0;
const PAGE_HEIGHT: f32 = 297.0;
const LEFT: f32 = 18.0;
const RIGHT: f32 = 192.0;
const CONTENT_BOTTOM: f32 = 30.0;
const MM_PER_PT: f32 = 25.4 / 72.0;

type RgbTuple = (f32, f32, f32);

const INK: RgbTuple = (0.12, 0.15, 0.20);
const MUTED: RgbTuple = (0.42, 0.46, 0.52);
const ACCENT: RgbTuple = (0.12, 0.31, 0.47);
const RULE: RgbTuple = (0.84, 0.87, 0.90);
const SOFT: RgbTuple = (0.96, 0.97, 0.98);
const WHITE: RgbTuple = (1.0, 1.0, 1.0);
const GREEN: RgbTuple = (0.13, 0.55, 0.35);
const AMBER: RgbTuple = (0.72, 0.46, 0.05);
const RED: RgbTuple = (0.72, 0.20, 0.22);
const SLATE: RgbTuple = (0.45, 0.48, 0.52);

fn color(rgb: RgbTuple) -> Color {
    Color::Rgb(Rgb::new(rgb.0, rgb.1, rgb.2, None))
}

fn ink() -> Color {
    color(INK)
}

fn muted() -> Color {
    color(MUTED)
}

fn accent() -> Color {
    color(ACCENT)
}

fn rule_color() -> Color {
    color(RULE)
}

fn soft() -> Color {
    color(SOFT)
}

fn white() -> Color {
    color(WHITE)
}

fn green() -> Color {
    color(GREEN)
}

fn amber() -> Color {
    color(AMBER)
}

fn red() -> Color {
    color(RED)
}

fn slate() -> Color {
    color(SLATE)
}

// ---------------------------------------------------------------------------
// Low-level drawing helpers
// ---------------------------------------------------------------------------

fn filled_rect(x1: f32, x2: f32, y1: f32, y2: f32, fill: Color) -> Vec<Op> {
    vec![
        Op::SetFillColor { col: fill },
        Op::DrawPolygon {
            polygon: Polygon {
                rings: vec![PolygonRing {
                    points: vec![
                        LinePoint {
                            p: Point::new(Mm(x1), Mm(y1)),
                            bezier: false,
                        },
                        LinePoint {
                            p: Point::new(Mm(x2), Mm(y1)),
                            bezier: false,
                        },
                        LinePoint {
                            p: Point::new(Mm(x2), Mm(y2)),
                            bezier: false,
                        },
                        LinePoint {
                            p: Point::new(Mm(x1), Mm(y2)),
                            bezier: false,
                        },
                    ],
                }],
                mode: PaintMode::Fill,
                winding_order: WindingOrder::NonZero,
            },
        },
    ]
}

fn draw_line(x1: f32, x2: f32, y: f32, stroke: Color, thickness: f32) -> Vec<Op> {
    vec![
        Op::SetOutlineColor { col: stroke },
        Op::SetOutlineThickness { pt: Pt(thickness) },
        Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(x1), Mm(y)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(x2), Mm(y)),
                        bezier: false,
                    },
                ],
                is_closed: false,
            },
        },
    ]
}

fn draw_text(text: &str, size: f32, x: f32, y: f32, font: BuiltinFont, fill: Color) -> Vec<Op> {
    vec![
        Op::StartTextSection,
        Op::SetFillColor { col: fill },
        Op::SetFontSizeBuiltinFont {
            size: Pt(size),
            font,
        },
        Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(y)),
        },
        Op::WriteTextBuiltinFont {
            items: vec![TextItem::Text(text.to_string())],
            font,
        },
        Op::EndTextSection,
    ]
}

fn draw_text_right(
    text: &str,
    size: f32,
    right: f32,
    y: f32,
    font: BuiltinFont,
    fill: Color,
) -> Vec<Op> {
    let width = text_width(text, size, font);
    draw_text(text, size, right - width, y, font, fill)
}

// ---------------------------------------------------------------------------
// Text metrics
// ---------------------------------------------------------------------------

// Adobe AFM advance widths (per 1000 em) for ASCII 32..=126. These let the
// exporter right-align money columns and wrap long descriptions without
// pulling in a font parsing dependency.
const HELVETICA_WIDTHS: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

const HELVETICA_BOLD_WIDTHS: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

fn text_width(text: &str, size: f32, font: BuiltinFont) -> f32 {
    let bold = matches!(
        font,
        BuiltinFont::HelveticaBold | BuiltinFont::HelveticaBoldOblique
    );
    let widths = if bold {
        &HELVETICA_BOLD_WIDTHS
    } else {
        &HELVETICA_WIDTHS
    };

    let units: u32 = text
        .chars()
        .map(|c| {
            let code = c as u32;
            if (32..=126).contains(&code) {
                widths[(code - 32) as usize] as u32
            } else {
                556
            }
        })
        .sum();

    units as f32 / 1000.0 * size * MM_PER_PT
}

fn wrap_text(text: &str, max_width: f32, size: f32, font: BuiltinFont) -> Vec<String> {
    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        if paragraph.trim().is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let separator = if current.is_empty() { "" } else { " " };
            let candidate = format!("{current}{separator}{word}");

            if text_width(&candidate, size, font) <= max_width {
                current = candidate;
                continue;
            }

            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }

            // A single word can still be wider than the column. Break it on
            // character boundaries rather than letting it run into the next
            // money column.
            let mut chunk = String::new();
            for ch in word.chars() {
                let mut next = chunk.clone();
                next.push(ch);
                if text_width(&next, size, font) > max_width && !chunk.is_empty() {
                    lines.push(std::mem::take(&mut chunk));
                }
                chunk.push(ch);
            }
            current = chunk;
        }

        if !current.is_empty() {
            lines.push(current);
        }
    }

    lines
}

// ---------------------------------------------------------------------------
// Invoice-specific content
// ---------------------------------------------------------------------------

fn company_name(settings: &Settings) -> &str {
    let name = settings.company_name.trim();
    if name.is_empty() {
        "Your Company"
    } else {
        name
    }
}

fn join_contact(phone: &str, email: &str) -> String {
    match (phone.trim(), email.trim()) {
        ("", "") => String::new(),
        ("", email) => email.to_string(),
        (phone, "") => phone.to_string(),
        (phone, email) => format!("{phone}  |  {email}"),
    }
}

fn format_qty(qty: Decimal) -> String {
    qty.normalize().to_string()
}

fn status_badge(invoice: &Invoice) -> (&'static str, Color) {
    if invoice.status == InvoiceStatus::Void {
        return ("VOID", slate());
    }
    if invoice.status == InvoiceStatus::Paid || invoice.is_fully_paid() {
        return ("PAID", green());
    }
    if invoice.status == InvoiceStatus::Overdue {
        return ("OVERDUE", red());
    }
    if invoice.amount_paid > Decimal::ZERO {
        return ("PARTIALLY PAID", amber());
    }
    match invoice.status {
        InvoiceStatus::Sent => ("SENT", accent()),
        _ => ("DRAFT", slate()),
    }
}

fn draw_status_pill(invoice: &Invoice, right: f32, baseline: f32) -> Vec<Op> {
    let (label, background) = status_badge(invoice);
    let size = 7.2;
    let width = text_width(label, size, BuiltinFont::HelveticaBold) + 6.0;

    let mut ops = Vec::new();
    ops.extend(filled_rect(
        right - width,
        right,
        baseline - 1.5,
        baseline + 4.3,
        background,
    ));
    ops.extend(draw_text(
        label,
        size,
        right - width + 3.0,
        baseline + 0.2,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    ops
}

fn draw_table_header(top: f32) -> Vec<Op> {
    let height = 8.0;
    let baseline = top - 5.3;

    let mut ops = Vec::new();
    ops.extend(filled_rect(LEFT, RIGHT, top - height, top, accent()));
    ops.extend(draw_text(
        "DESCRIPTION",
        7.0,
        LEFT + 3.0,
        baseline,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    ops.extend(draw_text_right(
        "QTY",
        7.0,
        124.0,
        baseline,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    ops.extend(draw_text_right(
        "RATE",
        7.0,
        158.0,
        baseline,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    ops.extend(draw_text_right(
        "AMOUNT",
        7.0,
        189.0,
        baseline,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    ops
}

fn draw_meta_box(invoice: &Invoice, top: f32, bottom: f32) -> Vec<Op> {
    let x1 = 120.0;
    let label_x = x1 + 5.0;
    let value_right = RIGHT - 5.0;

    let mut ops = Vec::new();
    ops.extend(filled_rect(x1, RIGHT, bottom, top, soft()));
    ops.extend(filled_rect(x1, x1 + 1.2, bottom, top, accent()));

    let due = invoice
        .due_date
        .map(|date| date.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "On receipt".to_string());

    let rows = [
        (
            "INVOICE DATE",
            invoice.invoice_date.format("%b %d, %Y").to_string(),
            false,
        ),
        ("DUE DATE", due, false),
        (
            "BALANCE DUE",
            format_currency(invoice.balance_due(), &invoice.currency),
            true,
        ),
    ];

    let mut y = top - 7.0;
    for (label, value, emphasis) in rows {
        ops.extend(draw_text(
            label,
            6.6,
            label_x,
            y,
            BuiltinFont::HelveticaBold,
            muted(),
        ));
        ops.extend(draw_text_right(
            &value,
            if emphasis { 9.5 } else { 8.5 },
            value_right,
            y,
            BuiltinFont::HelveticaBold,
            if emphasis { accent() } else { ink() },
        ));
        y -= 7.0;
    }

    ops
}

fn row_height(lines: usize) -> f32 {
    (lines.max(1) as f32 * 4.4 + 4.2).max(8.8)
}

fn draw_row(
    line: &InvoiceLine,
    description_lines: &[String],
    first_chunk: bool,
    index: usize,
    top: f32,
    currency: &str,
) -> (Vec<Op>, f32) {
    let height = row_height(description_lines.len());
    let mut ops = Vec::new();

    if first_chunk && index % 2 == 1 {
        ops.extend(filled_rect(LEFT, RIGHT, top - height, top, soft()));
    }

    let mut baseline = top - 5.2;
    for (line_index, text) in description_lines.iter().enumerate() {
        ops.extend(draw_text(
            text,
            9.0,
            LEFT + 3.0,
            baseline,
            BuiltinFont::Helvetica,
            ink(),
        ));

        if first_chunk && line_index == 0 {
            ops.extend(draw_text_right(
                &format_qty(line.qty),
                9.0,
                124.0,
                baseline,
                BuiltinFont::Helvetica,
                ink(),
            ));
            ops.extend(draw_text_right(
                &format_currency(line.rate, currency),
                9.0,
                158.0,
                baseline,
                BuiltinFont::Helvetica,
                ink(),
            ));
            ops.extend(draw_text_right(
                &format_currency(line.total, currency),
                9.0,
                189.0,
                baseline,
                BuiltinFont::HelveticaBold,
                ink(),
            ));
        }

        baseline -= 4.4;
    }

    ops.extend(draw_line(LEFT, RIGHT, top - height, rule_color(), 0.4));

    (ops, height)
}

fn draw_total_line(
    ops: &mut Vec<Op>,
    y: &mut f32,
    label: &str,
    value: &str,
    emphasis: bool,
    value_color: Color,
) {
    let size = if emphasis { 9.5 } else { 8.8 };
    ops.extend(draw_text(
        label,
        size,
        126.0,
        *y,
        if emphasis {
            BuiltinFont::HelveticaBold
        } else {
            BuiltinFont::Helvetica
        },
        if emphasis { ink() } else { muted() },
    ));
    ops.extend(draw_text_right(
        value,
        size,
        189.0,
        *y,
        BuiltinFont::HelveticaBold,
        value_color,
    ));
    *y -= 6.2;
}

fn draw_totals(invoice: &Invoice, top: f32) -> Vec<Op> {
    let mut ops = Vec::new();
    let mut y = top;

    draw_total_line(
        &mut ops,
        &mut y,
        "Subtotal",
        &format_currency(invoice.subtotal, &invoice.currency),
        false,
        ink(),
    );

    if invoice.discount_amount > Decimal::ZERO {
        let label = match invoice.discount_type {
            DiscountType::Percent => format!("Discount ({}%)", invoice.discount_rate),
            _ => "Discount".to_string(),
        };
        draw_total_line(
            &mut ops,
            &mut y,
            &label,
            &format!(
                "-{}",
                format_currency(invoice.discount_amount, &invoice.currency)
            ),
            false,
            red(),
        );
    }

    if invoice.tax_amount > Decimal::ZERO {
        let tax_name = if invoice.tax_name.trim().is_empty() {
            "Tax"
        } else {
            invoice.tax_name.trim()
        };
        let label = if invoice.tax_rate > Decimal::ZERO {
            format!("{} ({}%)", tax_name, invoice.tax_rate)
        } else {
            tax_name.to_string()
        };
        draw_total_line(
            &mut ops,
            &mut y,
            &label,
            &format_currency(invoice.tax_amount, &invoice.currency),
            false,
            ink(),
        );
    }

    y += 1.0;
    ops.extend(draw_line(120.0, RIGHT, y, rule_color(), 0.5));
    y -= 5.0;

    ops.extend(filled_rect(120.0, RIGHT, y - 2.0, y + 7.0, accent()));
    ops.extend(draw_text(
        "TOTAL",
        9.5,
        125.0,
        y + 1.2,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    ops.extend(draw_text_right(
        &format_currency(invoice.grand_total, &invoice.currency),
        10.5,
        187.0,
        y + 1.2,
        BuiltinFont::HelveticaBold,
        white(),
    ));
    y -= 11.0;

    if invoice.amount_paid > Decimal::ZERO {
        draw_total_line(
            &mut ops,
            &mut y,
            "Amount paid",
            &format!(
                "-{}",
                format_currency(invoice.amount_paid, &invoice.currency)
            ),
            false,
            green(),
        );
    }

    let balance = invoice.balance_due();
    draw_total_line(
        &mut ops,
        &mut y,
        "Balance due",
        &format_currency(balance, &invoice.currency),
        true,
        if balance > Decimal::ZERO {
            accent()
        } else {
            green()
        },
    );

    ops
}

fn draw_notes(layout: &mut Layout, invoice: &Invoice, settings: &Settings, top: f32) {
    let notes = invoice.notes.trim();
    if notes.is_empty() {
        return;
    }

    let lines = wrap_text(notes, 88.0, 8.5, BuiltinFont::Helvetica);
    let mut y = top;

    layout.current.extend(draw_text(
        "NOTES & TERMS",
        7.0,
        LEFT,
        y,
        BuiltinFont::HelveticaBold,
        muted(),
    ));
    y -= 5.2;

    for line in lines {
        if y < CONTENT_BOTTOM {
            layout.begin(PageKind::Summary, invoice, settings);
            y = layout.y;
        }
        layout.current.extend(draw_text(
            &line,
            8.5,
            LEFT,
            y,
            BuiltinFont::Helvetica,
            ink(),
        ));
        y -= 4.2;
    }
}

fn draw_footer(page: usize, total: usize, settings: &Settings) -> Vec<Op> {
    let mut ops = Vec::new();
    ops.extend(draw_line(LEFT, RIGHT, 24.0, rule_color(), 0.4));

    let contact = join_contact(&settings.company_phone, &settings.company_email);
    let mut left = company_name(settings).to_string();
    if !contact.is_empty() {
        left.push_str("  |  ");
        left.push_str(&contact);
    }

    ops.extend(draw_text(
        &left,
        7.0,
        LEFT,
        18.6,
        BuiltinFont::Helvetica,
        muted(),
    ));
    ops.extend(draw_text_right(
        &format!("Page {page} of {total}"),
        7.0,
        RIGHT,
        18.6,
        BuiltinFont::Helvetica,
        muted(),
    ));
    ops.extend(draw_text(
        "Thank you for your business.",
        8.0,
        LEFT,
        12.4,
        BuiltinFont::HelveticaOblique,
        muted(),
    ));

    ops
}

// ---------------------------------------------------------------------------
// Pagination
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum PageKind {
    First,
    Continuation,
    Summary,
}

struct Layout {
    pages: Vec<Vec<Op>>,
    current: Vec<Op>,
    y: f32,
}

impl Layout {
    fn new() -> Self {
        Self {
            pages: Vec::new(),
            current: Vec::new(),
            y: 0.0,
        }
    }

    fn begin(&mut self, kind: PageKind, invoice: &Invoice, settings: &Settings) {
        if !self.current.is_empty() {
            self.pages.push(std::mem::take(&mut self.current));
        }

        match kind {
            PageKind::First => {
                let rows_start = self.draw_first_page_header(invoice, settings);
                self.y = rows_start;
            }
            PageKind::Continuation => {
                self.draw_continuation_header(invoice, settings);
                self.current.extend(draw_table_header(267.0));
                self.y = 259.0;
            }
            PageKind::Summary => {
                self.draw_continuation_header(invoice, settings);
                self.y = 258.0;
            }
        }
    }

    fn finish(&mut self) {
        if !self.current.is_empty() {
            self.pages.push(std::mem::take(&mut self.current));
        }
    }

    fn draw_first_page_header(&mut self, invoice: &Invoice, settings: &Settings) -> f32 {
        let mut y = 277.0;

        let name_lines = wrap_text(
            company_name(settings),
            96.0,
            16.5,
            BuiltinFont::HelveticaBold,
        );
        for line in name_lines.iter().take(2) {
            self.current.extend(draw_text(
                line,
                16.5,
                LEFT,
                y,
                BuiltinFont::HelveticaBold,
                ink(),
            ));
            y -= 7.2;
        }
        y -= 0.6;

        let address = settings.company_address.trim();
        if !address.is_empty() {
            for line in wrap_text(address, 96.0, 8.5, BuiltinFont::Helvetica)
                .iter()
                .take(3)
            {
                self.current.extend(draw_text(
                    line,
                    8.5,
                    LEFT,
                    y,
                    BuiltinFont::Helvetica,
                    muted(),
                ));
                y -= 4.2;
            }
        }

        let contact = join_contact(&settings.company_phone, &settings.company_email);
        if !contact.is_empty() {
            self.current.extend(draw_text(
                &contact,
                8.5,
                LEFT,
                y,
                BuiltinFont::Helvetica,
                muted(),
            ));
            y -= 4.2;
        }

        let divider = (y - 2.0).clamp(243.0, 254.0);

        self.current.extend(draw_text_right(
            "INVOICE",
            28.0,
            RIGHT,
            277.0,
            BuiltinFont::HelveticaBold,
            accent(),
        ));
        self.current.extend(draw_text_right(
            &format!("Invoice {}", invoice.invoice_number),
            9.5,
            RIGHT,
            267.0,
            BuiltinFont::HelveticaBold,
            ink(),
        ));
        self.current.extend(draw_status_pill(invoice, RIGHT, 258.0));
        self.current
            .extend(draw_line(LEFT, RIGHT, divider, accent(), 1.1));

        self.current.extend(draw_text(
            "BILL TO",
            7.0,
            LEFT,
            divider - 9.0,
            BuiltinFont::HelveticaBold,
            muted(),
        ));

        let client = if invoice.client_name.trim().is_empty() {
            "Customer"
        } else {
            invoice.client_name.trim()
        };
        self.current.extend(draw_text(
            client,
            11.0,
            LEFT,
            divider - 16.0,
            BuiltinFont::HelveticaBold,
            ink(),
        ));

        let mut bill_y = divider - 22.0;
        for line in wrap_text(
            invoice.client_address.trim(),
            88.0,
            8.5,
            BuiltinFont::Helvetica,
        )
        .iter()
        .take(3)
        {
            self.current.extend(draw_text(
                line,
                8.5,
                LEFT,
                bill_y,
                BuiltinFont::Helvetica,
                muted(),
            ));
            bill_y -= 4.2;
        }

        self.current
            .extend(draw_meta_box(invoice, divider - 4.0, divider - 31.0));

        let table_top = (divider - 35.0).clamp(198.0, 218.0);
        self.current.extend(draw_table_header(table_top));
        table_top - 8.0
    }

    fn draw_continuation_header(&mut self, invoice: &Invoice, settings: &Settings) {
        self.current.extend(draw_text(
            company_name(settings),
            9.0,
            LEFT,
            281.0,
            BuiltinFont::HelveticaBold,
            ink(),
        ));
        self.current.extend(draw_text_right(
            &format!("Invoice {}", invoice.invoice_number),
            8.0,
            RIGHT,
            281.0,
            BuiltinFont::Helvetica,
            muted(),
        ));
        self.current
            .extend(draw_line(LEFT, RIGHT, 276.0, rule_color(), 0.5));
    }
}

fn layout_pages(invoice: &Invoice, settings: &Settings) -> Vec<Vec<Op>> {
    let mut layout = Layout::new();
    layout.begin(PageKind::First, invoice, settings);

    for (index, line) in invoice.lines.iter().enumerate() {
        let description = if line.description.trim().is_empty() {
            "Item".to_string()
        } else {
            line.description.trim().to_string()
        };
        let description_lines = wrap_text(&description, 78.0, 9.0, BuiltinFont::Helvetica);

        let mut start = 0;
        let mut first_chunk = true;

        while start < description_lines.len() {
            let available = layout.y - CONTENT_BOTTOM - 4.2;
            let max_lines = (available / 4.4).floor().max(1.0) as usize;

            if max_lines < 2 {
                layout.begin(PageKind::Continuation, invoice, settings);
                continue;
            }

            let end = (start + max_lines).min(description_lines.len());
            let chunk = &description_lines[start..end];
            let (ops, height) =
                draw_row(line, chunk, first_chunk, index, layout.y, &invoice.currency);
            layout.current.extend(ops);
            layout.y -= height;

            start = end;
            first_chunk = false;

            if start < description_lines.len() {
                layout.begin(PageKind::Continuation, invoice, settings);
            }
        }
    }

    if layout.y - 62.0 < CONTENT_BOTTOM {
        layout.begin(PageKind::Summary, invoice, settings);
    }

    let summary_top = layout.y - 6.0;
    layout.current.extend(draw_totals(invoice, summary_top));
    draw_notes(&mut layout, invoice, settings, summary_top);
    layout.finish();

    let total_pages = layout.pages.len();
    for (index, page) in layout.pages.iter_mut().enumerate() {
        page.extend(draw_footer(index + 1, total_pages, settings));
    }

    layout.pages
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    fn sample_invoice() -> Invoice {
        let mut invoice = Invoice::new(
            "INV-0042".to_string(),
            "$".to_string(),
            Decimal::from(10),
            "Tax".to_string(),
        );
        invoice.client_name = "Acme Corporation".to_string();
        invoice.client_address = "1 Infinite Loop\nCupertino, CA 95014".to_string();
        invoice.due_date = Some(invoice.invoice_date + chrono::Duration::days(14));
        invoice.lines.push(InvoiceLine::new(
            "Design and development services".to_string(),
            Decimal::from(12),
            Decimal::from(125),
        ));
        invoice.lines.push(InvoiceLine::new(
            "Hosting and maintenance".to_string(),
            Decimal::ONE,
            Decimal::from(250),
        ));
        invoice.compute_totals();
        invoice
    }

    #[test]
    fn text_width_is_monotonic() {
        let regular = text_width("A", 10.0, BuiltinFont::Helvetica);
        let bold = text_width("A", 10.0, BuiltinFont::HelveticaBold);
        assert!(regular > 0.0);
        assert!(bold > regular);
        assert_eq!(text_width("", 10.0, BuiltinFont::Helvetica), 0.0);
    }

    #[test]
    fn wrap_text_respects_width_and_paragraphs() {
        let lines = wrap_text(
            "A long description that should be wrapped into several lines\nSecond paragraph",
            30.0,
            9.0,
            BuiltinFont::Helvetica,
        );
        assert!(lines.len() > 2);
        for line in &lines {
            assert!(text_width(line, 9.0, BuiltinFont::Helvetica) <= 30.0);
        }
        assert!(lines.iter().any(|line| line == "Second paragraph"));
    }

    #[test]
    fn wrap_text_breaks_overlong_words() {
        let lines = wrap_text(
            "supercalifragilisticexpialidocious",
            20.0,
            9.0,
            BuiltinFont::Helvetica,
        );
        assert!(lines.len() > 1);
        for line in &lines {
            assert!(text_width(line, 9.0, BuiltinFont::Helvetica) <= 20.0);
        }
    }

    #[test]
    fn status_badge_reflects_payment_state() {
        let mut invoice = sample_invoice();
        assert_eq!(status_badge(&invoice).0, "DRAFT");

        invoice.status = InvoiceStatus::Sent;
        assert_eq!(status_badge(&invoice).0, "SENT");

        invoice.amount_paid = Decimal::from(10);
        assert_eq!(status_badge(&invoice).0, "PARTIALLY PAID");

        invoice.amount_paid = invoice.grand_total;
        assert_eq!(status_badge(&invoice).0, "PAID");

        invoice.status = InvoiceStatus::Overdue;
        invoice.amount_paid = Decimal::ZERO;
        assert_eq!(status_badge(&invoice).0, "OVERDUE");

        invoice.status = InvoiceStatus::Void;
        assert_eq!(status_badge(&invoice).0, "VOID");
    }

    #[test]
    fn long_invoices_paginate() {
        let mut invoice = sample_invoice();
        invoice.lines = (0..80)
            .map(|index| {
                InvoiceLine::new(
                    format!("Consulting work package number {index}"),
                    Decimal::ONE,
                    Decimal::from(75),
                )
            })
            .collect();
        invoice.compute_totals();

        let pages = layout_pages(&invoice, &Settings::default());
        assert!(pages.len() > 1);
        assert!(pages.iter().all(|page| !page.is_empty()));
    }

    #[test]
    fn minimal_invoice_renders_a_summary() {
        let mut invoice = Invoice::new(
            "INV-0001".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        invoice.compute_totals();

        let pages = layout_pages(&invoice, &Settings::default());
        assert_eq!(pages.len(), 1);
        assert!(!pages[0].is_empty());
    }

    #[test]
    fn long_notes_paginate() {
        let mut invoice = sample_invoice();
        invoice.notes = (0..120)
            .map(|index| format!("Payment term line number {index}."))
            .collect::<Vec<_>>()
            .join("\n");

        let pages = layout_pages(&invoice, &Settings::default());
        assert!(pages.len() > 1);
    }
}
