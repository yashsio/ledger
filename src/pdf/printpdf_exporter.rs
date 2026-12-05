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
        let mut doc = PdfDocument::new(&invoice.invoice_number);
        with_fonts(|fonts| {
            doc.resources.fonts.map.insert(
                font_id(FontFace::Regular),
                PdfFont::new(fonts.regular.clone()),
            );
            doc.resources
                .fonts
                .map
                .insert(font_id(FontFace::Bold), PdfFont::new(fonts.bold.clone()));
            doc.resources.fonts.map.insert(
                font_id(FontFace::Italic),
                PdfFont::new(fonts.italic.clone()),
            );
        });
        let logo = load_logo(&mut doc, settings);
        doc.metadata.info.document_title = format!("Invoice {}", invoice.invoice_number);
        let pages = layout_pages(invoice, settings, logo);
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
        crate::utils::restrict_dir(dir);

        let mut warnings = Vec::new();
        // Write to a sibling temp file first so a crash or full disk cannot
        // leave a truncated PDF where the previous export used to be.
        let temp = output_path.with_extension("pdf.tmp");
        let mut file = std::fs::File::create(&temp)?;
        doc.save_writer(&mut file, &PdfSaveOptions::default(), &mut warnings);
        file.sync_all()?;
        drop(file);
        crate::utils::restrict_file(&temp);
        std::fs::rename(&temp, output_path).or_else(|_| {
            // Windows cannot rename over an existing file.
            let _ = std::fs::remove_file(output_path);
            std::fs::copy(&temp, output_path)?;
            std::fs::remove_file(&temp)
        })?;
        crate::utils::restrict_file(output_path);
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
const FRAME: RgbTuple = (0.68, 0.72, 0.77);
const FRAME_LIGHT: RgbTuple = (0.88, 0.90, 0.92);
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

fn frame_color() -> Color {
    color(FRAME)
}

fn frame_light() -> Color {
    color(FRAME_LIGHT)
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
// Embedded fonts (DejaVu Sans family; full Unicode coverage for Latin scripts)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum FontFace {
    Regular,
    Bold,
    Italic,
}

struct Fonts {
    regular: ParsedFont,
    bold: ParsedFont,
    italic: ParsedFont,
}

thread_local! {
    // `ParsedFont` holds `Rc` tables, so it is deliberately neither `Send` nor
    // `Sync`. A thread-local cache keeps one copy per thread without unsafe
    // cross-thread sharing.
    static FONTS: std::cell::OnceCell<Fonts> = const { std::cell::OnceCell::new() };
}

fn with_fonts<R>(f: impl FnOnce(&Fonts) -> R) -> R {
    FONTS.with(|cell| f(cell.get_or_init(load_fonts)))
}

fn with_parsed_font<R>(face: FontFace, f: impl FnOnce(&ParsedFont) -> R) -> R {
    with_fonts(|fonts| {
        f(match face {
            FontFace::Regular => &fonts.regular,
            FontFace::Bold => &fonts.bold,
            FontFace::Italic => &fonts.italic,
        })
    })
}

fn load_fonts() -> Fonts {
    let mut warnings = Vec::new();
    let regular = ParsedFont::from_bytes(
        include_bytes!("../../assets/fonts/DejaVuSans.ttf"),
        0,
        &mut warnings,
    )
    .expect("embedded regular font is valid");
    let bold = ParsedFont::from_bytes(
        include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf"),
        0,
        &mut warnings,
    )
    .expect("embedded bold font is valid");
    let italic = ParsedFont::from_bytes(
        include_bytes!("../../assets/fonts/DejaVuSans-Oblique.ttf"),
        0,
        &mut warnings,
    )
    .expect("embedded italic font is valid");
    Fonts {
        regular,
        bold,
        italic,
    }
}

fn font_id(face: FontFace) -> FontId {
    FontId(match face {
        FontFace::Regular => "ledger-regular".to_string(),
        FontFace::Bold => "ledger-bold".to_string(),
        FontFace::Italic => "ledger-italic".to_string(),
    })
}

// ---------------------------------------------------------------------------
// Low-level drawing helpers
// ---------------------------------------------------------------------------

fn rect_polygon(x1: f32, x2: f32, y1: f32, y2: f32, mode: PaintMode) -> Polygon {
    Polygon {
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
        mode,
        winding_order: WindingOrder::NonZero,
    }
}

fn filled_rect(x1: f32, x2: f32, y1: f32, y2: f32, fill: Color) -> Vec<Op> {
    vec![
        Op::SetFillColor { col: fill },
        Op::DrawPolygon {
            polygon: rect_polygon(x1, x2, y1, y2, PaintMode::Fill),
        },
    ]
}

fn stroked_rect(x1: f32, x2: f32, y1: f32, y2: f32, stroke: Color, thickness: f32) -> Vec<Op> {
    vec![
        Op::SetOutlineColor { col: stroke },
        Op::SetOutlineThickness { pt: Pt(thickness) },
        Op::DrawPolygon {
            polygon: rect_polygon(x1, x2, y1, y2, PaintMode::Stroke),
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

fn draw_text(text: &str, size: f32, x: f32, y: f32, font: FontFace, fill: Color) -> Vec<Op> {
    let id = font_id(font);
    vec![
        Op::StartTextSection,
        Op::SetFillColor { col: fill },
        Op::SetFont {
            font: PdfFontHandle::External(id.clone()),
            size: Pt(size),
        },
        Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(y)),
        },
        Op::ShowText {
            items: vec![TextItem::Text(text.to_string())],
        },
        Op::EndTextSection,
    ]
}

fn draw_text_right(
    text: &str,
    size: f32,
    right: f32,
    y: f32,
    font: FontFace,
    fill: Color,
) -> Vec<Op> {
    let width = text_width(text, size, font);
    draw_text(text, size, right - width, y, font, fill)
}

// ---------------------------------------------------------------------------
// Text metrics
// ---------------------------------------------------------------------------

fn text_width(text: &str, size: f32, font: FontFace) -> f32 {
    with_parsed_font(font, |parsed| {
        let upem = parsed.pdf_font_metrics.units_per_em as f32;
        let units: f32 = text
            .chars()
            .map(|c| {
                parsed
                    .lookup_glyph_index(c as u32)
                    .and_then(|gid| parsed.get_glyph_width(gid).map(|w| w as f32))
                    .unwrap_or(upem * 0.5)
            })
            .sum();

        units / upem * size * MM_PER_PT
    })
}

fn wrap_text(text: &str, max_width: f32, size: f32, font: FontFace) -> Vec<String> {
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
    if invoice.is_fully_paid() {
        return ("PAID", green());
    }
    if invoice.status == InvoiceStatus::Overdue {
        return ("OVERDUE", red());
    }
    if invoice.amount_paid > Decimal::ZERO {
        return ("PARTIALLY PAID", amber());
    }
    match invoice.status {
        InvoiceStatus::Sent | InvoiceStatus::Paid => ("SENT", accent()),
        _ => ("DRAFT", slate()),
    }
}

fn draw_status_pill(invoice: &Invoice, right: f32, baseline: f32) -> Vec<Op> {
    let (label, background) = status_badge(invoice);
    let size = 7.2;
    let width = text_width(label, size, FontFace::Bold) + 6.0;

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
        FontFace::Bold,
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
        FontFace::Bold,
        white(),
    ));
    ops.extend(draw_text_right(
        "QTY",
        7.0,
        124.0,
        baseline,
        FontFace::Bold,
        white(),
    ));
    ops.extend(draw_text_right(
        "RATE",
        7.0,
        158.0,
        baseline,
        FontFace::Bold,
        white(),
    ));
    ops.extend(draw_text_right(
        "AMOUNT",
        7.0,
        189.0,
        baseline,
        FontFace::Bold,
        white(),
    ));
    ops
}

fn meta_box_height(invoice: &Invoice) -> f32 {
    let rows = if invoice.reference.trim().is_empty() {
        3
    } else {
        4
    };
    rows as f32 * 7.0 + 6.0
}

fn draw_meta_box(invoice: &Invoice, top: f32) -> Vec<Op> {
    let x1 = 120.0;
    let label_x = x1 + 5.0;
    let value_right = RIGHT - 5.0;
    let bottom = top - meta_box_height(invoice);

    let mut ops = Vec::new();
    ops.extend(filled_rect(x1, RIGHT, bottom, top, soft()));
    ops.extend(filled_rect(x1, x1 + 1.2, bottom, top, accent()));

    let due = invoice
        .due_date
        .map(|date| date.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "On receipt".to_string());

    let mut rows = vec![
        (
            "INVOICE DATE",
            invoice.invoice_date.format("%b %d, %Y").to_string(),
            false,
        ),
        ("DUE DATE", due, false),
    ];
    if !invoice.reference.trim().is_empty() {
        rows.push(("REFERENCE", invoice.reference.trim().to_string(), false));
    }
    rows.push((
        "BALANCE DUE",
        format_currency(invoice.balance_due(), &invoice.currency),
        true,
    ));

    let mut y = top - 7.0;
    for (label, value, emphasis) in rows {
        ops.extend(draw_text(label, 6.6, label_x, y, FontFace::Bold, muted()));
        ops.extend(draw_text_right(
            &value,
            if emphasis { 9.5 } else { 8.5 },
            value_right,
            y,
            FontFace::Bold,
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
            FontFace::Regular,
            ink(),
        ));

        if first_chunk && line_index == 0 {
            ops.extend(draw_text_right(
                &format_qty(line.qty),
                9.0,
                124.0,
                baseline,
                FontFace::Regular,
                ink(),
            ));
            ops.extend(draw_text_right(
                &format_currency(line.rate, currency),
                9.0,
                158.0,
                baseline,
                FontFace::Regular,
                ink(),
            ));
            ops.extend(draw_text_right(
                &format_currency(line.total, currency),
                9.0,
                189.0,
                baseline,
                FontFace::Bold,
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
            FontFace::Bold
        } else {
            FontFace::Regular
        },
        if emphasis { ink() } else { muted() },
    ));
    ops.extend(draw_text_right(
        value,
        size,
        189.0,
        *y,
        FontFace::Bold,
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

    let balance = invoice.balance_due();
    let has_payment = invoice.amount_paid > Decimal::ZERO;

    ops.extend(filled_rect(120.0, RIGHT, y - 2.0, y + 7.0, accent()));
    ops.extend(draw_text(
        if has_payment { "TOTAL" } else { "TOTAL DUE" },
        9.5,
        125.0,
        y + 1.2,
        FontFace::Bold,
        white(),
    ));
    ops.extend(draw_text_right(
        &format_currency(invoice.grand_total, &invoice.currency),
        10.5,
        187.0,
        y + 1.2,
        FontFace::Bold,
        white(),
    ));
    y -= 11.0;

    // When nothing has been paid, "Total" already is the amount due. Showing a
    // second identical balance line looks unpolished, so only break the
    // balance out once a payment has been recorded.
    if has_payment {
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
    }

    ops
}

fn mm_to_pt(mm: f32) -> f32 {
    mm * 72.0 / 25.4
}

fn totals_height(invoice: &Invoice) -> f32 {
    let mut lines = 1.0; // Subtotal
    if invoice.discount_amount > Decimal::ZERO {
        lines += 1.0;
    }
    if invoice.tax_amount > Decimal::ZERO {
        lines += 1.0;
    }
    let mut height = lines * 6.2 + 1.0 + 5.0 + 11.0;
    if invoice.amount_paid > Decimal::ZERO {
        height += 2.0 * 6.2;
    }
    height
}

fn payment_details_height(settings: &Settings) -> f32 {
    if !settings.has_payment_details() {
        return 0.0;
    }
    let bank_rows = [
        &settings.bank_name,
        &settings.bank_account_name,
        &settings.bank_account_number,
        &settings.bank_iban,
        &settings.bank_swift,
    ]
    .iter()
    .filter(|v| !v.trim().is_empty())
    .count();
    let bank_height = bank_rows as f32 * 4.2;
    let body_height = if !settings.payment_link.trim().is_empty() {
        bank_height.max(26.0)
    } else {
        bank_height
    };
    5.2 + body_height + 6.0
}

fn draw_payment_details(
    layout: &mut Layout,
    invoice: &Invoice,
    settings: &Settings,
    mut top: f32,
) -> f32 {
    if !settings.has_payment_details() {
        return top;
    }

    let bank_rows: Vec<(&str, &str)> = [
        ("BANK", settings.bank_name.trim()),
        ("ACCOUNT NAME", settings.bank_account_name.trim()),
        ("ACCOUNT NUMBER", settings.bank_account_number.trim()),
        ("IBAN", settings.bank_iban.trim()),
        ("SWIFT / BIC", settings.bank_swift.trim()),
    ]
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .collect();

    let has_qr = !settings.payment_link.trim().is_empty();
    let bank_height = bank_rows.len() as f32 * 4.2;
    let qr_size = 24.0;
    let body_height = if has_qr {
        bank_height + 4.0 + qr_size + 4.0
    } else {
        bank_height
    };
    let required = 5.2 + body_height + 6.0;

    if top - required < CONTENT_BOTTOM {
        layout.begin(PageKind::Summary, invoice, settings);
        top = layout.y;
    }

    let mut y = top;
    layout.current.extend(draw_text(
        "PAYMENT DETAILS",
        7.0,
        LEFT,
        y,
        FontFace::Bold,
        muted(),
    ));
    y -= 5.2;

    let bank_start_y = y;
    for (label, value) in &bank_rows {
        layout
            .current
            .extend(draw_text(label, 6.2, LEFT, y, FontFace::Bold, muted()));
        layout.current.extend(draw_text(
            value,
            8.2,
            LEFT + 28.0,
            y,
            FontFace::Regular,
            ink(),
        ));
        y -= 4.2;
    }

    if has_qr {
        let qr_size = 24.0;
        let qr_x = LEFT;
        let qr_top = bank_start_y - bank_height - 2.0;
        layout.current.extend(filled_rect(
            qr_x,
            qr_x + qr_size,
            qr_top - qr_size,
            qr_top,
            white(),
        ));

        if let Ok(code) = qrcode::QrCode::new(settings.payment_link.trim().as_bytes()) {
            let width = code.width();
            let scale = qr_size / width as f32;
            for (index, color) in code.to_colors().iter().enumerate() {
                if *color == qrcode::Color::Dark {
                    let x = index % width;
                    let row = index / width;
                    let mx = qr_x + x as f32 * scale;
                    let my = qr_top - (row as f32 + 1.0) * scale;
                    layout
                        .current
                        .extend(filled_rect(mx, mx + scale, my, my + scale, ink()));
                }
            }
        }

        layout.current.extend(draw_text(
            "Scan to pay",
            6.2,
            qr_x + 4.0,
            qr_top - qr_size - 3.2,
            FontFace::Italic,
            muted(),
        ));
    }

    bank_start_y - body_height - 4.0
}

fn draw_notes(layout: &mut Layout, invoice: &Invoice, settings: &Settings, top: f32) -> f32 {
    let notes = invoice.notes.trim();
    if notes.is_empty() {
        let y = draw_payment_details(layout, invoice, settings, top);
        return y;
    }

    let lines = wrap_text(notes, 88.0, 8.5, FontFace::Regular);
    let mut y = top;

    layout.current.extend(draw_text(
        "NOTES & TERMS",
        7.0,
        LEFT,
        y,
        FontFace::Bold,
        muted(),
    ));
    y -= 5.2;

    for line in lines {
        if y < CONTENT_BOTTOM {
            layout.begin(PageKind::Summary, invoice, settings);
            y = layout.y;
        }
        layout
            .current
            .extend(draw_text(&line, 8.5, LEFT, y, FontFace::Regular, ink()));
        y -= 4.2;
    }

    draw_payment_details(layout, invoice, settings, y - 2.0)
}

fn load_logo(doc: &mut PdfDocument, settings: &Settings) -> Option<Logo> {
    let path = settings.company_logo_path.trim();
    if path.is_empty() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let mut warnings = Vec::new();
    let raw = RawImage::decode_from_bytes(&bytes, &mut warnings).ok()?;
    let xobject = doc.add_image(&raw);

    let max_w = 26.0;
    let max_h = 14.0;
    let aspect = raw.width as f32 / raw.height.max(1) as f32;
    let (target_w, target_h) = if aspect >= max_w / max_h {
        (max_w, max_w / aspect)
    } else {
        (max_h * aspect, max_h)
    };

    Some(Logo {
        xobject,
        width_px: raw.width,
        height_px: raw.height,
        target_w_mm: target_w,
        target_h_mm: target_h,
    })
}

fn draw_watermark(invoice: &Invoice) -> Vec<Op> {
    let label = match invoice.status {
        InvoiceStatus::Void => "VOID",
        InvoiceStatus::Draft => "DRAFT",
        _ => return Vec::new(),
    };

    let mut ops = vec![Op::SaveGraphicsState];
    ops.push(Op::SetTextMatrix {
        matrix: TextMatrix::TranslateRotate(Pt(mm_to_pt(58.0)), Pt(mm_to_pt(150.0)), 35.0),
    });
    ops.extend(draw_text(
        label,
        86.0,
        0.0,
        0.0,
        FontFace::Bold,
        color((0.90, 0.91, 0.94)),
    ));
    ops.push(Op::RestoreGraphicsState);
    ops
}

fn draw_page_frame() -> Vec<Op> {
    // A restrained double rule keeps every page visually contained and gives
    // the document a finished, letterhead-like edge without competing with the
    // content. The short accent segment at the top-left subtly ties the frame
    // to the invoice's brand colour.
    const OUTER: f32 = 8.0;
    const INNER: f32 = 9.4;

    let mut ops = stroked_rect(
        OUTER,
        PAGE_WIDTH - OUTER,
        OUTER,
        PAGE_HEIGHT - OUTER,
        frame_color(),
        0.6,
    );
    ops.extend(stroked_rect(
        INNER,
        PAGE_WIDTH - INNER,
        INNER,
        PAGE_HEIGHT - INNER,
        frame_light(),
        0.25,
    ));
    ops.extend(draw_line(
        OUTER,
        OUTER + 42.0,
        PAGE_HEIGHT - OUTER,
        accent(),
        1.4,
    ));
    ops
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
        FontFace::Regular,
        muted(),
    ));
    ops.extend(draw_text_right(
        &format!("Page {page} of {total}"),
        7.0,
        RIGHT,
        18.6,
        FontFace::Regular,
        muted(),
    ));
    ops.extend(draw_text(
        "Thank you for your business.",
        8.0,
        LEFT,
        12.4,
        FontFace::Italic,
        muted(),
    ));

    ops
}

struct Logo {
    xobject: XObjectId,
    width_px: usize,
    height_px: usize,
    target_w_mm: f32,
    target_h_mm: f32,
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
    logo: Option<Logo>,
}

impl Layout {
    fn new(logo: Option<Logo>) -> Self {
        Self {
            pages: Vec::new(),
            current: Vec::new(),
            y: 0.0,
            logo,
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
                self.draw_continuation_header(invoice, settings, true);
                self.current.extend(draw_table_header(267.0));
                self.y = 259.0;
            }
            PageKind::Summary => {
                self.draw_continuation_header(invoice, settings, false);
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

        let has_logo = self.logo.is_some();
        let name_x = if has_logo { LEFT + 28.0 } else { LEFT };
        let name_width = if has_logo { 68.0 } else { 96.0 };
        let text_width = name_width;

        if let Some(logo) = self.logo.as_ref() {
            let h = logo.target_h_mm;
            let w = logo.target_w_mm;
            let bottom = 285.0 - h;
            self.current.push(Op::UseXobject {
                id: logo.xobject.clone(),
                transform: XObjectTransform {
                    translate_x: Some(Pt(mm_to_pt(LEFT))),
                    translate_y: Some(Pt(mm_to_pt(bottom))),
                    scale_x: Some(w * 72.0 / 25.4 / logo.width_px as f32),
                    scale_y: Some(h * 72.0 / 25.4 / logo.height_px as f32),
                    dpi: Some(72.0),
                    rotate: None,
                },
            });
        }

        let name_lines = wrap_text(company_name(settings), text_width, 16.5, FontFace::Bold);
        for line in name_lines.iter().take(2) {
            self.current
                .extend(draw_text(line, 16.5, name_x, y, FontFace::Bold, ink()));
            y -= 7.2;
        }
        y -= 0.6;

        let address = settings.company_address.trim();
        if !address.is_empty() {
            for line in wrap_text(address, text_width, 8.5, FontFace::Regular)
                .iter()
                .take(3)
            {
                self.current
                    .extend(draw_text(line, 8.5, name_x, y, FontFace::Regular, muted()));
                y -= 4.2;
            }
        }

        let contact = join_contact(&settings.company_phone, &settings.company_email);
        if !contact.is_empty() {
            self.current.extend(draw_text(
                &contact,
                8.5,
                name_x,
                y,
                FontFace::Regular,
                muted(),
            ));
            y -= 4.2;
        }

        if !settings.company_tax_id.trim().is_empty() {
            self.current.extend(draw_text(
                &format!("Tax / VAT ID: {}", settings.company_tax_id.trim()),
                8.0,
                name_x,
                y,
                FontFace::Regular,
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
            FontFace::Bold,
            accent(),
        ));
        self.current.extend(draw_text_right(
            &format!("Invoice {}", invoice.invoice_number),
            9.5,
            RIGHT,
            267.0,
            FontFace::Bold,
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
            FontFace::Bold,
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
            FontFace::Bold,
            ink(),
        ));

        let mut bill_y = divider - 22.0;
        for line in wrap_text(invoice.client_address.trim(), 88.0, 8.5, FontFace::Regular)
            .iter()
            .take(3)
        {
            self.current.extend(draw_text(
                line,
                8.5,
                LEFT,
                bill_y,
                FontFace::Regular,
                muted(),
            ));
            bill_y -= 4.2;
        }

        if !invoice.client_tax_id.trim().is_empty() {
            self.current.extend(draw_text(
                &format!("Tax / VAT ID: {}", invoice.client_tax_id.trim()),
                8.0,
                LEFT,
                bill_y,
                FontFace::Regular,
                muted(),
            ));
        }

        self.current.extend(draw_meta_box(invoice, divider - 4.0));

        let table_top = (divider - 4.0 - meta_box_height(invoice) - 4.0).clamp(194.0, 214.0);
        self.current.extend(draw_table_header(table_top));
        table_top - 8.0
    }

    fn draw_continuation_header(
        &mut self,
        invoice: &Invoice,
        settings: &Settings,
        continued: bool,
    ) {
        self.current.extend(draw_text(
            company_name(settings),
            9.0,
            LEFT,
            281.0,
            FontFace::Bold,
            ink(),
        ));
        self.current.extend(draw_text_right(
            &format!("Invoice {}", invoice.invoice_number),
            8.0,
            RIGHT,
            281.0,
            FontFace::Regular,
            muted(),
        ));
        if continued {
            self.current.extend(draw_text_right(
                "CONTINUED",
                7.0,
                RIGHT,
                271.0,
                FontFace::Bold,
                muted(),
            ));
        }
        self.current
            .extend(draw_line(LEFT, RIGHT, 276.0, rule_color(), 0.5));
    }
}

fn layout_pages(invoice: &Invoice, settings: &Settings, logo: Option<Logo>) -> Vec<Vec<Op>> {
    let mut layout = Layout::new(logo);
    layout.begin(PageKind::First, invoice, settings);

    for (index, line) in invoice.lines.iter().enumerate() {
        let description = if line.description.trim().is_empty() {
            "Item".to_string()
        } else {
            line.description.trim().to_string()
        };
        let description_lines = wrap_text(&description, 78.0, 9.0, FontFace::Regular);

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

    let payment_height = payment_details_height(settings);
    if layout.y - 6.0 - totals_height(invoice) - 6.0 - payment_height < CONTENT_BOTTOM {
        layout.begin(PageKind::Summary, invoice, settings);
    }

    let summary_top = layout.y - 6.0;
    layout.current.extend(draw_totals(invoice, summary_top));
    let _ = draw_notes(&mut layout, invoice, settings, summary_top);
    layout.finish();

    let total_pages = layout.pages.len();
    for (index, page) in layout.pages.iter_mut().enumerate() {
        let mut ops = draw_page_frame();
        ops.extend(draw_watermark(invoice));
        ops.append(page);
        ops.extend(draw_footer(index + 1, total_pages, settings));
        *page = ops;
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
        let regular = text_width("A", 10.0, FontFace::Regular);
        let bold = text_width("A", 10.0, FontFace::Bold);
        assert!(regular > 0.0);
        assert!(bold > regular);
        assert_eq!(text_width("", 10.0, FontFace::Regular), 0.0);
    }

    #[test]
    fn wrap_text_respects_width_and_paragraphs() {
        let lines = wrap_text(
            "A long description that should be wrapped into several lines\nSecond paragraph",
            30.0,
            9.0,
            FontFace::Regular,
        );
        assert!(lines.len() > 2);
        for line in &lines {
            assert!(text_width(line, 9.0, FontFace::Regular) <= 30.0);
        }
        assert!(lines.iter().any(|line| line == "Second paragraph"));
    }

    #[test]
    fn wrap_text_breaks_overlong_words() {
        let lines = wrap_text(
            "supercalifragilisticexpialidocious",
            20.0,
            9.0,
            FontFace::Regular,
        );
        assert!(lines.len() > 1);
        for line in &lines {
            assert!(text_width(line, 9.0, FontFace::Regular) <= 20.0);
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
    fn zero_total_or_underpaid_invoice_is_not_marked_paid() {
        let mut invoice = Invoice::new(
            "INV-EMPTY".to_string(),
            "$".to_string(),
            Decimal::ZERO,
            "Tax".to_string(),
        );
        assert_eq!(status_badge(&invoice).0, "DRAFT");

        invoice.status = InvoiceStatus::Paid;
        assert_eq!(status_badge(&invoice).0, "SENT");
    }

    #[test]
    fn every_page_is_framed() {
        let pages = layout_pages(&sample_invoice(), &Settings::default(), None);
        for page in &pages {
            let strokes = page
                .iter()
                .filter(|op| {
                    matches!(
                        op,
                        Op::DrawPolygon { polygon } if polygon.mode == PaintMode::Stroke
                    )
                })
                .count();
            assert!(strokes >= 2, "page is missing its border");
        }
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

        let pages = layout_pages(&invoice, &Settings::default(), None);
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

        let pages = layout_pages(&invoice, &Settings::default(), None);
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

        let pages = layout_pages(&invoice, &Settings::default(), None);
        assert!(pages.len() > 1);
    }
}
