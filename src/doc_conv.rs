use std::path::Path;

use anyhow::{Context, Result};
use pulldown_cmark::{html, Options, Parser};

use crate::format::Format;

/// Convert a document from one format to another.
pub fn convert_document(
    input: &Path,
    output: &Path,
    from: Format,
    to: Format,
    verbose: bool,
) -> Result<()> {
    if verbose {
        eprintln!(
            "Converting {} → {}: {} → {}",
            from,
            to,
            input.display(),
            output.display()
        );
    }

    match (from, to) {
        // Markdown conversions
        (Format::Markdown, Format::Html) => md_to_html(input, output, verbose),
        (Format::Markdown, Format::Pdf) => md_to_pdf(input, output, verbose),

        // HTML conversions
        (Format::Html, Format::Pdf) => html_to_pdf(input, output, verbose),
        (Format::Html, Format::Text) => html_to_text(input, output, verbose),

        // Text conversions
        (Format::Text, Format::Html) => text_to_html(input, output, verbose),
        (Format::Text, Format::Pdf) => text_to_pdf(input, output, verbose),

        // CSV/JSON conversions
        (Format::Csv, Format::Json) => csv_to_json(input, output, verbose),
        (Format::Csv, Format::Tsv) => csv_to_tsv(input, output, verbose),
        (Format::Json, Format::Csv) => json_to_csv(input, output, verbose),

        _ => anyhow::bail!("Unsupported document conversion: {} → {}", from, to),
    }
}

/// Convert Markdown to HTML.
fn md_to_html(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let md_content = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read Markdown file: {}", input.display()))?;

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(&md_content, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    std::fs::write(output, &html_output)
        .with_context(|| format!("Failed to write HTML file: {}", output.display()))?;

    if verbose {
        eprintln!("Converted {} chars of Markdown to HTML", md_content.len());
    }

    Ok(())
}

/// Convert Markdown to PDF (via HTML intermediate).
fn md_to_pdf(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let md_content = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read Markdown file: {}", input.display()))?;

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(&md_content, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    // Strip HTML tags for PDF rendering
    let plain_text = strip_html_tags(&html_output);
    let paragraphs: Vec<&str> = plain_text.lines().collect();

    write_text_to_pdf(output, &paragraphs, verbose)?;

    if verbose {
        eprintln!("Converted Markdown to PDF (via HTML)");
    }

    Ok(())
}

/// Convert HTML to PDF.
fn html_to_pdf(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let html_content = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read HTML file: {}", input.display()))?;

    let plain_text = strip_html_tags(&html_content);
    let paragraphs: Vec<&str> = plain_text.lines().collect();

    write_text_to_pdf(output, &paragraphs, verbose)?;

    if verbose {
        eprintln!("Converted HTML to PDF");
    }

    Ok(())
}

/// Convert HTML to plain text.
fn html_to_text(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let html_content = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read HTML file: {}", input.display()))?;

    let plain_text = strip_html_tags(&html_content);

    std::fs::write(output, &plain_text)
        .with_context(|| format!("Failed to write text file: {}", output.display()))?;

    if verbose {
        eprintln!("Converted HTML to plain text ({} chars)", plain_text.len());
    }

    Ok(())
}

/// Convert plain text to HTML.
fn text_to_html(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let text = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read text file: {}", input.display()))?;

    let mut html_output = String::from("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n<title>Converted Document</title>\n</head>\n<body>\n");

    for line in text.lines() {
        if line.trim().is_empty() {
            html_output.push_str("<br>\n");
        } else {
            html_output.push_str(&format!("<p>{}</p>\n", escape_html(line)));
        }
    }

    html_output.push_str("</body>\n</html>");

    std::fs::write(output, &html_output)
        .with_context(|| format!("Failed to write HTML file: {}", output.display()))?;

    if verbose {
        eprintln!("Converted text to HTML ({} chars)", text.len());
    }

    Ok(())
}

/// Convert plain text to PDF.
fn text_to_pdf(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let text = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read text file: {}", input.display()))?;

    let paragraphs: Vec<&str> = text.lines().collect();
    write_text_to_pdf(output, &paragraphs, verbose)?;

    if verbose {
        eprintln!("Converted text to PDF");
    }

    Ok(())
}

/// Convert CSV to JSON.
fn csv_to_json(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let mut rdr = csv::Reader::from_path(input)
        .with_context(|| format!("Failed to read CSV file: {}", input.display()))?;

    let headers: Vec<String> = rdr
        .headers()
        .with_context(|| "Failed to read CSV headers")?
        .iter()
        .map(|h| h.to_string())
        .collect();

    let mut records: Vec<serde_json::Value> = Vec::new();

    for result in rdr.records() {
        let record = result.with_context(|| "Failed to read CSV record")?;
        let mut map = serde_json::Map::new();
        for (i, field) in record.iter().enumerate() {
            if let Some(header) = headers.get(i) {
                // Try to parse as number, fall back to string
                let value = if let Ok(n) = field.parse::<i64>() {
                    serde_json::Value::Number(n.into())
                } else if let Ok(n) = field.parse::<f64>() {
                    serde_json::json!(n)
                } else if field == "true" || field == "false" {
                    serde_json::Value::Bool(field == "true")
                } else {
                    serde_json::Value::String(field.to_string())
                };
                map.insert(header.clone(), value);
            }
        }
        records.push(serde_json::Value::Object(map));
    }

    let json =
        serde_json::to_string_pretty(&records).with_context(|| "Failed to serialize JSON")?;

    std::fs::write(output, &json)
        .with_context(|| format!("Failed to write JSON file: {}", output.display()))?;

    if verbose {
        eprintln!("Converted CSV to JSON ({} records)", records.len());
    }

    Ok(())
}

/// Convert CSV to TSV.
fn csv_to_tsv(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let mut rdr = csv::Reader::from_path(input)
        .with_context(|| format!("Failed to read CSV file: {}", input.display()))?;

    let mut tsv_output = String::new();

    // Write headers
    if let Some(headers) = rdr.headers().ok() {
        let tsv_headers: Vec<&str> = headers.iter().collect();
        tsv_output.push_str(&tsv_headers.join("\t"));
        tsv_output.push('\n');
    }

    // Write records
    let mut count = 0;
    for result in rdr.records() {
        let record = result.with_context(|| "Failed to read CSV record")?;
        let fields: Vec<&str> = record.iter().collect();
        tsv_output.push_str(&fields.join("\t"));
        tsv_output.push('\n');
        count += 1;
    }

    std::fs::write(output, &tsv_output)
        .with_context(|| format!("Failed to write TSV file: {}", output.display()))?;

    if verbose {
        eprintln!("Converted CSV to TSV ({} records)", count);
    }

    Ok(())
}

/// Convert JSON array of objects to CSV.
fn json_to_csv(input: &Path, output: &Path, verbose: bool) -> Result<()> {
    let json_content = std::fs::read_to_string(input)
        .with_context(|| format!("Failed to read JSON file: {}", input.display()))?;

    let records: Vec<serde_json::Value> = serde_json::from_str(&json_content)
        .with_context(|| "Failed to parse JSON (expected array of objects)")?;

    if records.is_empty() {
        anyhow::bail!("JSON array is empty");
    }

    // Collect all unique headers
    let mut headers: Vec<String> = Vec::new();
    let mut header_set = std::collections::HashSet::new();

    for record in &records {
        if let Some(obj) = record.as_object() {
            for key in obj.keys() {
                if !header_set.contains(key) {
                    header_set.insert(key.clone());
                    headers.push(key.clone());
                }
            }
        }
    }

    let mut wtr = csv::Writer::from_path(output)
        .with_context(|| format!("Failed to create CSV file: {}", output.display()))?;

    // Write headers
    wtr.write_record(&headers)
        .with_context(|| "Failed to write CSV headers")?;

    // Write records
    for record in &records {
        if let Some(obj) = record.as_object() {
            let row: Vec<String> = headers
                .iter()
                .map(|h| {
                    obj.get(h)
                        .map(|v| match v {
                            serde_json::Value::String(s) => s.clone(),
                            serde_json::Value::Number(n) => n.to_string(),
                            serde_json::Value::Bool(b) => b.to_string(),
                            serde_json::Value::Null => String::new(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default()
                })
                .collect();
            wtr.write_record(&row)
                .with_context(|| "Failed to write CSV record")?;
        }
    }

    wtr.flush().with_context(|| "Failed to flush CSV writer")?;

    if verbose {
        eprintln!(
            "Converted JSON to CSV ({} records, {} columns)",
            records.len(),
            headers.len()
        );
    }

    Ok(())
}

/// Strip HTML tags from a string, preserving text content.
fn strip_html_tags(html_input: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    let mut in_script = false;
    let mut in_style = false;

    let lower = html_input.to_lowercase();

    let chars: Vec<char> = html_input.chars().collect();
    let lower_chars: Vec<char> = lower.chars().collect();
    let len = chars.len();

    let mut i = 0;
    while i < len {
        if chars[i] == '<' {
            let remaining: String = lower_chars[i..].iter().take(8).collect();
            if remaining.starts_with("<script") {
                in_script = true;
            } else if remaining.starts_with("</script") {
                in_script = false;
                i += 1;
                while i < len && chars[i] != '>' {
                    i += 1;
                }
                i += 1;
                continue;
            } else if remaining.starts_with("<style") {
                in_style = true;
            } else if remaining.starts_with("</style") {
                in_style = false;
                i += 1;
                while i < len && chars[i] != '>' {
                    i += 1;
                }
                i += 1;
                continue;
            }

            in_tag = true;
        } else if chars[i] == '>' {
            in_tag = false;
            let before: String = if i >= 4 {
                lower_chars[i - 4..i].iter().collect()
            } else {
                String::new()
            };
            if before.ends_with("br")
                || before.ends_with("p")
                || before.ends_with("div")
                || before.ends_with("li")
                || before.ends_with("h1")
                || before.ends_with("h2")
                || before.ends_with("h3")
                || before.ends_with("h4")
                || before.ends_with("h5")
                || before.ends_with("h6")
            {
                result.push('\n');
            }
        } else if !in_tag && !in_script && !in_style {
            result.push(chars[i]);
        }
        i += 1;
    }

    // Clean up whitespace
    let lines: Vec<&str> = result.lines().collect();
    let cleaned: Vec<String> = lines
        .iter()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                String::new()
            } else {
                let words: Vec<&str> = trimmed.split_whitespace().collect();
                words.join(" ")
            }
        })
        .collect();

    cleaned.join("\n")
}

/// Escape HTML special characters.
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Write text paragraphs to a PDF file using printpdf.
fn write_text_to_pdf(output: &Path, paragraphs: &[&str], verbose: bool) -> Result<()> {
    use printpdf::*;
    use std::fs::File;
    use std::io::BufWriter;

    let (doc, page1, layer1) = PdfDocument::new(
        "Converted Document",
        Mm(210.0), // A4 width
        Mm(297.0), // A4 height
        "Layer 1",
    );

    let font = doc
        .add_builtin_font(BuiltinFont::TimesRoman)
        .with_context(|| "Failed to add built-in font")?;

    let page_width = Mm(210.0);
    let page_height = Mm(297.0);
    let _margin_left = Mm(25.0);
    let _margin_top = Mm(25.0);
    let line_height = 14.0; // points
    let font_size = 11.0;

    let mut current_y = 297.0 - 25.0; // mm from bottom
    let mut current_page = page1;
    let mut current_layer_id = layer1;

    for paragraph in paragraphs {
        if paragraph.trim().is_empty() {
            current_y -= line_height * 1.5 * 0.352778; // convert pt to mm approx
            if current_y < 25.0 {
                let (new_page, new_layer) = doc.add_page(page_width, page_height, "Layer");
                current_page = new_page;
                current_layer_id = new_layer;
                current_y = 297.0 - 25.0;
            }
            continue;
        }

        let words: Vec<&str> = paragraph.split_whitespace().collect();
        let mut current_line = String::new();

        for word in &words {
            let test_line = if current_line.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", current_line, word)
            };

            // Approximate width (rough: ~2.8mm per char at 11pt)
            let approx_width = test_line.len() as f64 * font_size * 0.28;

            if approx_width > (210.0 - 50.0) && !current_line.is_empty() {
                if current_y < 25.0 {
                    let (new_page, new_layer) = doc.add_page(page_width, page_height, "Layer");
                    current_page = new_page;
                    current_layer_id = new_layer;
                    current_y = 297.0 - 25.0;
                }

                let layer_ref = doc.get_page(current_page).get_layer(current_layer_id);
                layer_ref.use_text(&current_line, font_size, Mm(25.0), Mm(current_y), &font);

                current_y -= line_height * 0.352778;
                current_line = word.to_string();
            } else {
                current_line = test_line;
            }
        }

        if !current_line.is_empty() {
            if current_y < 25.0 {
                let (new_page, new_layer) = doc.add_page(page_width, page_height, "Layer");
                current_page = new_page;
                current_layer_id = new_layer;
                current_y = 297.0 - 25.0;
            }

            let layer_ref = doc.get_page(current_page).get_layer(current_layer_id);
            layer_ref.use_text(&current_line, font_size, Mm(25.0), Mm(current_y), &font);

            current_y -= line_height * 0.352778;
        }
    }

    let file = File::create(output)
        .with_context(|| format!("Failed to create PDF file: {}", output.display()))?;
    let mut writer = BufWriter::new(file);
    doc.save(&mut writer)
        .with_context(|| "Failed to save PDF")?;

    if verbose {
        eprintln!("Generated PDF: {}", output.display());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_strip_html_tags() {
        let html = "<html><body><h1>Hello</h1><p>World</p></body></html>";
        let text = strip_html_tags(html);
        assert!(text.contains("Hello"));
        assert!(text.contains("World"));
        assert!(!text.contains("<h1>"));
        assert!(!text.contains("</p>"));
    }

    #[test]
    fn test_escape_html() {
        assert_eq!(escape_html("a & b"), "a &amp; b");
        assert_eq!(escape_html("<div>"), "&lt;div&gt;");
        assert_eq!(escape_html("\"quoted\""), "&quot;quoted&quot;");
    }

    #[test]
    fn test_csv_to_json() {
        let csv_content = "name,age,city\nAlice,30,NYC\nBob,25,LA\n";
        let tmp_dir = std::env::temp_dir().join("file_converter_test");
        std::fs::create_dir_all(&tmp_dir).unwrap();

        let input_path = tmp_dir.join("test_input.csv");
        let output_path = tmp_dir.join("test_output.json");

        let mut f = std::fs::File::create(&input_path).unwrap();
        f.write_all(csv_content.as_bytes()).unwrap();
        drop(f);

        csv_to_json(&input_path, &output_path, false).unwrap();

        let json_content = std::fs::read_to_string(&output_path).unwrap();
        let records: Vec<serde_json::Value> = serde_json::from_str(&json_content).unwrap();

        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["name"], "Alice");
        assert_eq!(records[0]["age"], 30);
        assert_eq!(records[0]["city"], "NYC");
        assert_eq!(records[1]["name"], "Bob");
        assert_eq!(records[1]["age"], 25);
        assert_eq!(records[1]["city"], "LA");

        std::fs::remove_dir_all(&tmp_dir).unwrap();
    }

    #[test]
    fn test_csv_to_tsv() {
        let csv_content = "name,age\nAlice,30\nBob,25\n";
        let tmp_dir = std::env::temp_dir().join("file_converter_test_tsv");
        std::fs::create_dir_all(&tmp_dir).unwrap();

        let input_path = tmp_dir.join("test_input.csv");
        let output_path = tmp_dir.join("test_output.tsv");

        let mut f = std::fs::File::create(&input_path).unwrap();
        f.write_all(csv_content.as_bytes()).unwrap();
        drop(f);

        csv_to_tsv(&input_path, &output_path, false).unwrap();

        let tsv_content = std::fs::read_to_string(&output_path).unwrap();
        let lines: Vec<&str> = tsv_content.lines().collect();

        assert_eq!(lines[0], "name\tage");
        assert_eq!(lines[1], "Alice\t30");
        assert_eq!(lines[2], "Bob\t25");

        std::fs::remove_dir_all(&tmp_dir).unwrap();
    }

    #[test]
    fn test_md_to_html() {
        let md_content = "# Hello\n\nThis is a **test**.";
        let tmp_dir = std::env::temp_dir().join("file_converter_test_md");
        std::fs::create_dir_all(&tmp_dir).unwrap();

        let input_path = tmp_dir.join("test.md");
        let output_path = tmp_dir.join("test.html");

        std::fs::write(&input_path, md_content).unwrap();

        md_to_html(&input_path, &output_path, false).unwrap();

        let html_content = std::fs::read_to_string(&output_path).unwrap();
        assert!(html_content.contains("<h1>Hello</h1>"));
        assert!(html_content.contains("<strong>test</strong>"));

        std::fs::remove_dir_all(&tmp_dir).unwrap();
    }
}
