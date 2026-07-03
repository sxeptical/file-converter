use std::fmt;

/// Supported file formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    // Image
    Png,
    Jpeg,
    WebP,
    Bmp,
    Gif,
    Tiff,
    // Audio
    Wav,
    Mp3,
    Flac,
    Ogg,
    Aiff,
    // Document
    Markdown,
    Html,
    Text,
    Pdf,
    Csv,
    Json,
    Tsv,
    // Video
    Mp4,
    Mkv,
    Webm,
    Mov,
    Avi,
}

/// Format categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Image,
    Audio,
    Document,
    Video,
}

impl Format {
    pub fn category(self) -> Category {
        match self {
            Format::Png
            | Format::Jpeg
            | Format::WebP
            | Format::Bmp
            | Format::Gif
            | Format::Tiff => Category::Image,
            Format::Wav | Format::Mp3 | Format::Flac | Format::Ogg | Format::Aiff => {
                Category::Audio
            }
            Format::Markdown
            | Format::Html
            | Format::Text
            | Format::Pdf
            | Format::Csv
            | Format::Json
            | Format::Tsv => Category::Document,
            Format::Mp4 | Format::Mkv | Format::Webm | Format::Mov | Format::Avi => Category::Video,
        }
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Format::Png => "PNG",
            Format::Jpeg => "JPEG",
            Format::WebP => "WEBP",
            Format::Bmp => "BMP",
            Format::Gif => "GIF",
            Format::Tiff => "TIFF",
            Format::Wav => "WAV",
            Format::Mp3 => "MP3",
            Format::Flac => "FLAC",
            Format::Ogg => "OGG",
            Format::Aiff => "AIFF",
            Format::Markdown => "Markdown",
            Format::Html => "HTML",
            Format::Text => "Text",
            Format::Pdf => "PDF",
            Format::Csv => "CSV",
            Format::Json => "JSON",
            Format::Tsv => "TSV",
            Format::Mp4 => "MP4",
            Format::Mkv => "MKV",
            Format::Webm => "WebM",
            Format::Mov => "MOV",
            Format::Avi => "AVI",
        };
        write!(f, "{}", s)
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Category::Image => write!(f, "Image"),
            Category::Audio => write!(f, "Audio"),
            Category::Document => write!(f, "Document"),
            Category::Video => write!(f, "Video"),
        }
    }
}

/// Look up a format from a file extension string (case-insensitive).
pub fn format_from_extension(ext: &str) -> Option<Format> {
    match ext.to_lowercase().as_str() {
        "png" => Some(Format::Png),
        "jpg" | "jpeg" => Some(Format::Jpeg),
        "webp" => Some(Format::WebP),
        "bmp" => Some(Format::Bmp),
        "gif" => Some(Format::Gif),
        "tiff" | "tif" => Some(Format::Tiff),
        "wav" => Some(Format::Wav),
        "mp3" => Some(Format::Mp3),
        "flac" => Some(Format::Flac),
        "ogg" => Some(Format::Ogg),
        "aiff" | "aif" => Some(Format::Aiff),
        "md" | "markdown" => Some(Format::Markdown),
        "html" | "htm" => Some(Format::Html),
        "txt" | "text" => Some(Format::Text),
        "pdf" => Some(Format::Pdf),
        "csv" => Some(Format::Csv),
        "json" => Some(Format::Json),
        "tsv" => Some(Format::Tsv),
        "mp4" => Some(Format::Mp4),
        "mkv" => Some(Format::Mkv),
        "webm" => Some(Format::Webm),
        "mov" => Some(Format::Mov),
        "avi" => Some(Format::Avi),
        _ => None,
    }
}

/// Get the default file extension for a format.
pub fn format_to_extension(fmt: Format) -> &'static str {
    match fmt {
        Format::Png => "png",
        Format::Jpeg => "jpg",
        Format::WebP => "webp",
        Format::Bmp => "bmp",
        Format::Gif => "gif",
        Format::Tiff => "tiff",
        Format::Wav => "wav",
        Format::Mp3 => "mp3",
        Format::Flac => "flac",
        Format::Ogg => "ogg",
        Format::Aiff => "aiff",
        Format::Markdown => "md",
        Format::Html => "html",
        Format::Text => "txt",
        Format::Pdf => "pdf",
        Format::Csv => "csv",
        Format::Json => "json",
        Format::Tsv => "tsv",
        Format::Mp4 => "mp4",
        Format::Mkv => "mkv",
        Format::Webm => "webm",
        Format::Mov => "mov",
        Format::Avi => "avi",
    }
}

/// Get all supported conversion pairs grouped by category.
pub fn supported_conversions() -> Vec<(Category, Vec<(Format, Format)>)> {
    let image_fmts = [
        Format::Png,
        Format::Jpeg,
        Format::WebP,
        Format::Bmp,
        Format::Gif,
        Format::Tiff,
    ];
    let mut image_pairs = Vec::new();
    for &from in &image_fmts {
        for &to in &image_fmts {
            if from != to {
                image_pairs.push((from, to));
            }
        }
    }

    // Audio: any supported decode format -> WAV (pure-Rust limitation)
    let audio_decode_fmts = [
        Format::Mp3,
        Format::Flac,
        Format::Ogg,
        Format::Aiff,
        Format::Wav,
    ];
    let mut audio_pairs = Vec::new();
    for &from in &audio_decode_fmts {
        audio_pairs.push((from, Format::Wav));
    }

    let doc_pairs = vec![
        (Format::Markdown, Format::Html),
        (Format::Markdown, Format::Pdf),
        (Format::Html, Format::Pdf),
        (Format::Html, Format::Text),
        (Format::Text, Format::Html),
        (Format::Text, Format::Pdf),
        (Format::Csv, Format::Json),
        (Format::Csv, Format::Tsv),
        (Format::Json, Format::Csv),
    ];

    let video_fmts = [
        Format::Mp4,
        Format::Mkv,
        Format::Webm,
        Format::Mov,
        Format::Avi,
    ];
    let mut video_pairs = Vec::new();
    for &from in &video_fmts {
        for &to in &video_fmts {
            if from != to {
                video_pairs.push((from, to));
            }
        }
    }

    vec![
        (Category::Image, image_pairs),
        (Category::Audio, audio_pairs),
        (Category::Document, doc_pairs),
        (Category::Video, video_pairs),
    ]
}

/// Get valid output formats for a given input format.
pub fn valid_output_formats(input: Format) -> Vec<Format> {
    supported_conversions()
        .into_iter()
        .flat_map(|(_, pairs)| pairs)
        .filter(move |(from, _)| *from == input)
        .map(|(_, to)| to)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_from_extension() {
        assert_eq!(format_from_extension("png"), Some(Format::Png));
        assert_eq!(format_from_extension("jpg"), Some(Format::Jpeg));
        assert_eq!(format_from_extension("jpeg"), Some(Format::Jpeg));
        assert_eq!(format_from_extension("webp"), Some(Format::WebP));
        assert_eq!(format_from_extension("bmp"), Some(Format::Bmp));
        assert_eq!(format_from_extension("gif"), Some(Format::Gif));
        assert_eq!(format_from_extension("tiff"), Some(Format::Tiff));
        assert_eq!(format_from_extension("tif"), Some(Format::Tiff));
        assert_eq!(format_from_extension("wav"), Some(Format::Wav));
        assert_eq!(format_from_extension("mp3"), Some(Format::Mp3));
        assert_eq!(format_from_extension("flac"), Some(Format::Flac));
        assert_eq!(format_from_extension("ogg"), Some(Format::Ogg));
        assert_eq!(format_from_extension("aiff"), Some(Format::Aiff));
        assert_eq!(format_from_extension("md"), Some(Format::Markdown));
        assert_eq!(format_from_extension("html"), Some(Format::Html));
        assert_eq!(format_from_extension("htm"), Some(Format::Html));
        assert_eq!(format_from_extension("txt"), Some(Format::Text));
        assert_eq!(format_from_extension("pdf"), Some(Format::Pdf));
        assert_eq!(format_from_extension("csv"), Some(Format::Csv));
        assert_eq!(format_from_extension("json"), Some(Format::Json));
        assert_eq!(format_from_extension("tsv"), Some(Format::Tsv));
        assert_eq!(format_from_extension("mp4"), Some(Format::Mp4));
        assert_eq!(format_from_extension("mkv"), Some(Format::Mkv));
        assert_eq!(format_from_extension("webm"), Some(Format::Webm));
        assert_eq!(format_from_extension("mov"), Some(Format::Mov));
        assert_eq!(format_from_extension("avi"), Some(Format::Avi));
        assert_eq!(format_from_extension("xyz"), None);
    }

    #[test]
    fn test_format_to_extension() {
        assert_eq!(format_to_extension(Format::Png), "png");
        assert_eq!(format_to_extension(Format::Jpeg), "jpg");
        assert_eq!(format_to_extension(Format::WebP), "webp");
        assert_eq!(format_to_extension(Format::Mp3), "mp3");
        assert_eq!(format_to_extension(Format::Markdown), "md");
        assert_eq!(format_to_extension(Format::Pdf), "pdf");
        assert_eq!(format_to_extension(Format::Mp4), "mp4");
    }

    #[test]
    fn test_format_category() {
        assert_eq!(Format::Png.category(), Category::Image);
        assert_eq!(Format::Mp3.category(), Category::Audio);
        assert_eq!(Format::Markdown.category(), Category::Document);
        assert_eq!(Format::Mp4.category(), Category::Video);
    }

    #[test]
    fn test_supported_conversions_not_empty() {
        let conversions = supported_conversions();
        assert!(!conversions.is_empty());
        for (cat, pairs) in &conversions {
            assert!(!pairs.is_empty(), "Category {} has no conversions", cat);
        }
    }
}
