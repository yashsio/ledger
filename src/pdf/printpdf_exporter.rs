use std::path::Path;

use printpdf::*;
use rust_decimal::Decimal;

use super::exporter::{PdfExporter, PdfResult};
use crate::models::{Invoice, Settings};

pub struct PrintPdfExporter;

impl PdfExporter for PrintPdfExporter {
    fn export_invoice(
        &self,
        invoice: &Invoice,
        settings: &Settings,
        output_path: &Path,
    ) -> PdfResult<()> {
        let mut doc = PdfDocument::new(&invoice.invoice_number);
        let mut ops: Vec<Op> = Vec::new();

        ops.extend(draw_border());
        ops.extend(draw_header(settings));
        ops.extend(draw_invoice_title(invoice));
        ops.extend(draw_client_and_dates(invoice));
        ops.extend(draw_line_items_table(invoice));
        ops.extend(draw_totals(invoice));
        ops.extend(draw_footer(invoice, settings));

        let page = PdfPage::new(Mm(210.0), Mm(297.0), ops);
        doc.pages.push(page);

        let dir = output_path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;

        let mut warnings = Vec::new();
        let mut file = std::fs::File::create(output_path)?;
        doc.save_writer(&mut file, &PdfSaveOptions::default(), &mut warnings);
        Ok(())
    }
}

fn draw_border() -> Vec<Op> {
    let primary = Color::Rgb(Rgb::new(0.2, 0.4, 0.6, None));

    vec![
        Op::SetOutlineColor { col: primary },
        Op::SetOutlineThickness { pt: Pt(1.5) },
        Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(5.0), Mm(5.0)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(205.0), Mm(5.0)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(205.0), Mm(292.0)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(5.0), Mm(292.0)),
                        bezier: false,
                    },
                ],
                is_closed: true,
            },
        },
        Op::SetOutlineThickness { pt: Pt(0.5) },
        Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(7.0), Mm(7.0)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(203.0), Mm(7.0)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(203.0), Mm(290.0)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(7.0), Mm(290.0)),
                        bezier: false,
                    },
                ],
                is_closed: true,
            },
        },
    ]
}

fn filled_rect(x1: f32, x2: f32, y1: f32, y2: f32, color: Color) -> Vec<Op> {
    vec![
        Op::SetFillColor { col: color },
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

fn draw_text(text: &str, size: f32, x: f32, y: f32, font: BuiltinFont, color: Color) -> Vec<Op> {
    vec![
        Op::StartTextSection,
        Op::SetFillColor { col: color },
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

fn draw_text_bold(text: &str, size: f32, x: f32, y: f32) -> Vec<Op> {
    draw_text(
        text,
        size,
        x,
        y,
        BuiltinFont::HelveticaBold,
        Color::Rgb(Rgb::new(0.1, 0.1, 0.1, None)),
    )
}

fn draw_text_regular(text: &str, size: f32, x: f32, y: f32) -> Vec<Op> {
    draw_text(
        text,
        size,
        x,
        y,
        BuiltinFont::Helvetica,
        Color::Rgb(Rgb::new(0.1, 0.1, 0.1, None)),
    )
}

fn draw_text_italic(text: &str, size: f32, x: f32, y: f32) -> Vec<Op> {
    draw_text(
        text,
        size,
        x,
        y,
        BuiltinFont::HelveticaOblique,
        Color::Rgb(Rgb::new(0.4, 0.4, 0.4, None)),
    )
}

fn draw_text_colored(
    text: &str,
    size: f32,
    x: f32,
    y: f32,
    font: BuiltinFont,
    color: Color,
) -> Vec<Op> {
    draw_text(text, size, x, y, font, color)
}

fn currency_format(amount: Decimal, currency: &str) -> String {
    let rounded = amount.round_dp(2);
    let formatted = format!("{}", rounded);
    let parts: Vec<&str> = formatted.split('.').collect();
    let int_part = parts[0];
    let dec_part = parts.get(1).unwrap_or(&"00");
    let with_commas = add_commas(int_part);
    format!("{}{}.{}", currency, with_commas, dec_part)
}

fn add_commas(s: &str) -> String {
    let negative = s.starts_with('-');
    let digits: Vec<char> = if negative {
        s[1..].chars().collect()
    } else {
        s.chars().collect()
    };
    if digits.len() <= 3 {
        return s.to_string();
    }
    let mut result = String::new();
    for (i, d) in digits.iter().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.insert(0, ',');
        }
        result.insert(0, *d);
    }
    if negative {
        result.insert(0, '-');
    }
    result
}

fn draw_header(settings: &Settings) -> Vec<Op> {
    let mut ops = Vec::new();

    if !settings.company_name.is_empty() {
        ops.extend(draw_text_bold(&settings.company_name, 20.0, 60.0, 265.0));
    }
    if !settings.company_address.is_empty() {
        ops.extend(draw_text_regular(
            &settings.company_address,
            9.0,
            60.0,
            258.0,
        ));
    }
    let contact = format!(
        "{}{}",
        settings.company_phone,
        if !settings.company_phone.is_empty() && !settings.company_email.is_empty() {
            "  |  "
        } else {
            ""
        }
    );
    let contact_email = format!("{}{}", contact, settings.company_email);
    if !contact_email.is_empty() {
        ops.extend(draw_text_italic(&contact_email, 8.0, 60.0, 253.0));
    }

    ops
}

fn draw_invoice_title(invoice: &Invoice) -> Vec<Op> {
    let mut ops = Vec::new();
    let primary = Color::Rgb(Rgb::new(0.2, 0.4, 0.6, None));

    ops.extend(draw_text_bold("INVOICE", 28.0, 15.0, 245.0));
    ops.extend(filled_rect(150.0, 200.0, 241.0, 249.0, primary));
    ops.extend(draw_text(
        &invoice.invoice_number,
        12.0,
        155.0,
        243.0,
        BuiltinFont::HelveticaBold,
        Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)),
    ));

    ops
}

fn draw_client_and_dates(invoice: &Invoice) -> Vec<Op> {
    let mut ops = Vec::new();
    let muted = Color::Rgb(Rgb::new(0.5, 0.5, 0.5, None));

    ops.extend(draw_text_bold("BILL TO", 9.0, 15.0, 233.0));
    if !invoice.client_name.is_empty() {
        ops.extend(draw_text_bold(&invoice.client_name, 12.0, 15.0, 227.0));
    }
    if !invoice.client_address.is_empty() {
        ops.extend(draw_text_regular(&invoice.client_address, 9.0, 15.0, 220.0));
    }

    ops.extend(draw_text_colored(
        "Invoice Date:",
        8.0,
        130.0,
        233.0,
        BuiltinFont::Helvetica,
        muted.clone(),
    ));
    ops.extend(draw_text_bold(
        &invoice.invoice_date.format("%Y-%m-%d").to_string(),
        9.0,
        130.0,
        227.0,
    ));

    if let Some(due) = invoice.due_date {
        ops.extend(draw_text_colored(
            "Due Date:",
            8.0,
            130.0,
            217.0,
            BuiltinFont::Helvetica,
            muted,
        ));
        ops.extend(draw_text_bold(
            &due.format("%Y-%m-%d").to_string(),
            9.0,
            130.0,
            211.0,
        ));
    }

    ops
}

fn draw_line_items_table(invoice: &Invoice) -> Vec<Op> {
    let mut ops = Vec::new();
    let primary = Color::Rgb(Rgb::new(0.2, 0.4, 0.6, None));
    let light_gray = Color::Rgb(Rgb::new(0.95, 0.95, 0.95, None));
    let white = Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None));

    let mut y: f32 = 203.0;

    ops.extend(filled_rect(15.0, 195.0, y - 2.0, y + 6.0, primary));
    ops.extend(draw_text_colored(
        "DESCRIPTION",
        8.0,
        17.0,
        y,
        BuiltinFont::Helvetica,
        white.clone(),
    ));
    ops.extend(draw_text_colored(
        "QTY",
        8.0,
        115.0,
        y,
        BuiltinFont::Helvetica,
        white.clone(),
    ));
    ops.extend(draw_text_colored(
        "RATE",
        8.0,
        145.0,
        y,
        BuiltinFont::Helvetica,
        white.clone(),
    ));
    ops.extend(draw_text_colored(
        "TOTAL",
        8.0,
        172.0,
        y,
        BuiltinFont::Helvetica,
        white,
    ));

    y -= 8.0;

    for (i, line) in invoice.lines.iter().enumerate() {
        if i % 2 == 0 {
            ops.extend(filled_rect(
                15.0,
                195.0,
                y - 2.0,
                y + 4.0,
                light_gray.clone(),
            ));
        }

        ops.extend(draw_text_regular(&line.description, 9.0, 17.0, y));
        ops.extend(draw_text_regular(&line.qty.to_string(), 9.0, 118.0, y));
        ops.extend(draw_text_regular(
            &currency_format(line.rate, &invoice.currency),
            9.0,
            140.0,
            y,
        ));
        ops.extend(draw_text_regular(
            &currency_format(line.total, &invoice.currency),
            9.0,
            170.0,
            y,
        ));

        y -= 7.0;
    }

    ops
}

fn draw_totals(invoice: &Invoice) -> Vec<Op> {
    let mut ops = Vec::new();
    let primary = Color::Rgb(Rgb::new(0.2, 0.4, 0.6, None));
    let red = Color::Rgb(Rgb::new(0.8, 0.2, 0.2, None));

    let mut y: f32 = 185.0;

    ops.extend(draw_text_regular("Subtotal:", 9.0, 140.0, y));
    ops.extend(draw_text_bold(
        &currency_format(invoice.subtotal, &invoice.currency),
        9.0,
        170.0,
        y,
    ));
    y -= 7.0;

    if invoice.discount_amount > Decimal::ZERO {
        ops.extend(draw_text_regular(
            &format!("{}:", invoice.discount_type),
            9.0,
            140.0,
            y,
        ));
        ops.extend(draw_text_colored(
            &format!(
                "-{}",
                currency_format(invoice.discount_amount, &invoice.currency)
            ),
            9.0,
            170.0,
            y,
            BuiltinFont::HelveticaBold,
            red,
        ));
        y -= 7.0;
    }

    if invoice.tax_amount > Decimal::ZERO {
        ops.extend(draw_text_regular(
            &format!("{} ({}%):", invoice.tax_name, invoice.tax_rate),
            9.0,
            140.0,
            y,
        ));
        ops.extend(draw_text_bold(
            &currency_format(invoice.tax_amount, &invoice.currency),
            9.0,
            170.0,
            y,
        ));
        y -= 7.0;
    }

    ops.push(Op::SetOutlineColor {
        col: Color::Rgb(Rgb::new(0.6, 0.6, 0.6, None)),
    });
    ops.push(Op::SetOutlineThickness { pt: Pt(0.5) });
    ops.push(Op::DrawLine {
        line: Line {
            points: vec![
                LinePoint {
                    p: Point::new(Mm(140.0), Mm(y + 2.0)),
                    bezier: false,
                },
                LinePoint {
                    p: Point::new(Mm(195.0), Mm(y + 2.0)),
                    bezier: false,
                },
            ],
            is_closed: false,
        },
    });
    y -= 4.0;

    ops.extend(filled_rect(140.0, 195.0, y - 3.0, y + 5.0, primary));
    ops.extend(draw_text_colored(
        "TOTAL",
        11.0,
        142.0,
        y,
        BuiltinFont::HelveticaBold,
        Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)),
    ));
    ops.extend(draw_text_colored(
        &currency_format(invoice.grand_total, &invoice.currency),
        11.0,
        168.0,
        y,
        BuiltinFont::HelveticaBold,
        Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)),
    ));

    ops
}

fn draw_footer(invoice: &Invoice, settings: &Settings) -> Vec<Op> {
    let mut ops = Vec::new();

    if !invoice.notes.is_empty() {
        ops.extend(draw_text_bold("Notes:", 9.0, 15.0, 60.0));
        ops.extend(draw_text_italic(&invoice.notes, 8.0, 15.0, 53.0));
    }

    ops.push(Op::SetOutlineColor {
        col: Color::Rgb(Rgb::new(0.6, 0.6, 0.6, None)),
    });
    ops.push(Op::SetOutlineThickness { pt: Pt(0.5) });
    ops.push(Op::DrawLine {
        line: Line {
            points: vec![
                LinePoint {
                    p: Point::new(Mm(15.0), Mm(25.0)),
                    bezier: false,
                },
                LinePoint {
                    p: Point::new(Mm(195.0), Mm(25.0)),
                    bezier: false,
                },
            ],
            is_closed: false,
        },
    });

    ops.extend(draw_text_italic(
        "Thank you for your business!",
        9.0,
        70.0,
        18.0,
    ));

    if !settings.company_name.is_empty() {
        ops.extend(draw_text_regular(&settings.company_name, 8.0, 70.0, 12.0));
    }

    ops
}
