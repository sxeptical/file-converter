use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;

use crate::convert::{self, ConvertOptions};
use crate::format::{self, Category, Format};

type ConvertResult = std::result::Result<PathBuf, String>;

/// Main application state.
pub struct FileConverterApp {
    // Input
    input_path: String,
    detected_format: Option<Format>,

    // Output
    output_path: String,
    selected_output: Option<Format>,
    valid_outputs: Vec<Format>,

    // Options
    quality: u8, // Image quality 0-100
    crf: u32,    // Video CRF 0-51, default 23

    // Conversion state
    status: String,
    converting: bool,
    receiver: Option<mpsc::Receiver<ConvertResult>>,

    // UI state
    show_about: bool,
}

impl Default for FileConverterApp {
    fn default() -> Self {
        Self {
            input_path: String::new(),
            detected_format: None,
            output_path: String::new(),
            selected_output: None,
            valid_outputs: Vec::new(),
            quality: 90,
            crf: 23,
            status: String::new(),
            converting: false,
            receiver: None,
            show_about: false,
        }
    }
}

impl FileConverterApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    // ── File dialogs ─────────────────────────────────────────────────

    fn pick_input_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "All Supported",
                &[
                    "png", "jpg", "jpeg", "webp", "bmp", "gif", "tiff", "tif", "wav", "mp3",
                    "flac", "ogg", "aiff", "aif", "md", "html", "htm", "txt", "pdf", "csv", "json",
                    "tsv", "mp4", "mkv", "webm", "mov", "avi",
                ],
            )
            .pick_file()
        {
            self.input_path = path.display().to_string();
            self.detect_input_format();
        }
    }

    fn pick_output_file(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title("Save As");

        // Add filters for valid output formats
        if self.detected_format.is_some() {
            for &fmt in &self.valid_outputs {
                let ext = format::format_to_extension(fmt);
                dialog = dialog.add_filter(&fmt.to_string(), &[ext]);
            }
        }

        if let Some(path) = dialog.save_file() {
            self.output_path = path.display().to_string();
            // Try to detect output format from the extension
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if let Some(fmt) = format::format_from_extension(ext) {
                    if self.valid_outputs.contains(&fmt) {
                        self.selected_output = Some(fmt);
                    }
                }
            }
        }
    }

    // ── Format detection ─────────────────────────────────────────────

    fn detect_input_format(&mut self) {
        let path = std::path::Path::new(&self.input_path);
        match convert::detect_format(path) {
            Ok(fmt) => {
                self.detected_format = Some(fmt);
                self.valid_outputs = format::valid_output_formats(fmt);
                // Auto-select first valid output if none selected or current is invalid
                if self.selected_output.is_none()
                    || !self.valid_outputs.contains(&self.selected_output.unwrap())
                {
                    self.selected_output = self.valid_outputs.first().copied();
                }
                self.update_output_path_extension();
                self.status = format!("Detected: {} ({})", fmt, fmt.category());
            }
            Err(e) => {
                self.detected_format = None;
                self.valid_outputs.clear();
                self.selected_output = None;
                self.status = format!("Could not detect format: {}", e);
            }
        }
    }

    fn update_output_path_extension(&mut self) {
        if self.output_path.is_empty() {
            return;
        }
        if let Some(fmt) = self.selected_output {
            let path = std::path::Path::new(&self.output_path);
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let parent = path.parent().unwrap_or(std::path::Path::new("."));
                let ext = format::format_to_extension(fmt);
                self.output_path = parent
                    .join(format!("{}.{}", stem, ext))
                    .display()
                    .to_string();
            }
        }
    }

    // ── Conversion ───────────────────────────────────────────────────

    fn start_conversion(&mut self) {
        let input = PathBuf::from(&self.input_path);
        let output = PathBuf::from(&self.output_path);
        let from = match self.detected_format {
            Some(f) => f,
            None => return,
        };
        let to = match self.selected_output {
            Some(f) => f,
            None => return,
        };

        let quality = if from.category() == Category::Image {
            Some(self.quality)
        } else {
            None
        };
        let crf = if from.category() == Category::Video {
            Some(self.crf)
        } else {
            None
        };

        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.converting = true;
        self.status = "Converting...".to_string();

        std::thread::spawn(move || {
            let options = ConvertOptions {
                quality,
                crf,
                verbose: false,
            };
            let result = convert::convert(&input, &output, from, to, &options)
                .map(|()| output)
                .map_err(|e| format!("{}", e));
            let _ = tx.send(result);
        });
    }

    fn can_convert(&self) -> bool {
        !self.input_path.is_empty()
            && !self.output_path.is_empty()
            && self.detected_format.is_some()
            && self.selected_output.is_some()
            && !self.converting
    }
}

impl eframe::App for FileConverterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // ── Poll for conversion results ──────────────────────────────
        if let Some(receiver) = &self.receiver {
            match receiver.try_recv() {
                Ok(result) => {
                    self.converting = false;
                    self.receiver = None;
                    match result {
                        Ok(path) => {
                            self.status = format!("Conversion complete: {}", path.display());
                        }
                        Err(e) => {
                            self.status = format!("Error: {}", e);
                        }
                    }
                }
                Err(mpsc::TryRecvError::Empty) => {
                    // Still converting — request another repaint soon
                    ui.ctx().request_repaint_after(Duration::from_millis(100));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.converting = false;
                    self.receiver = None;
                    self.status = "Conversion thread crashed unexpectedly.".to_string();
                }
            }
        }

        // ── About window ─────────────────────────────────────────────
        if self.show_about {
            egui::Window::new("About File Converter")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ui.ctx(), |ui| {
                    ui.heading("File Converter v0.2.0");
                    ui.separator();
                    ui.label(
                        "A local file converter for images, audio, documents, and video.",
                    );
                    ui.add_space(8.0);
                    ui.label("Supported conversions:");
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Image:").strong(),
                    );
                    ui.label(
                        "  Pure Rust (image crate) — PNG, JPEG, WEBP, BMP, GIF, TIFF",
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Audio:").strong(),
                    );
                    ui.label(
                        "  Pure Rust (symphonia + hound) — decode any to WAV",
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Document:").strong(),
                    );
                    ui.label(
                        "  Pure Rust (pulldown-cmark, printpdf, csv) — Markdown, HTML, Text, PDF, CSV, JSON, TSV",
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Video:").strong(),
                    );
                    ui.label(
                        "  Requires ffmpeg — MP4, MKV, WebM, MOV, AVI",
                    );
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(
                        "All conversions run locally. No data leaves your machine.",
                    );
                    ui.add_space(4.0);
                    if ui.button("Close").clicked() {
                        self.show_about = false;
                    }
                });
        }

        // ── Main UI ──────────────────────────────────────────────────
        egui::panel::Panel::top("header").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("File Converter");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("About").clicked() {
                        self.show_about = true;
                    }
                });
            });
        });

        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.add_space(8.0);

            // ── Input file row ───────────────────────────────────────
            ui.horizontal(|ui| {
                ui.label("Input:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.input_path)
                        .desired_width(420.0)
                        .hint_text("Select a file..."),
                );
                if ui.button("Browse...").clicked() {
                    self.pick_input_file();
                }
            });

            if let Some(fmt) = self.detected_format {
                ui.label(format!("Detected: {} ({})", fmt, fmt.category()));
            }

            ui.add_space(8.0);

            // ── Output path row ──────────────────────────────────────
            ui.horizontal(|ui| {
                ui.label("Output:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.output_path)
                        .desired_width(420.0)
                        .hint_text("Select output path..."),
                );
                if ui.button("Save As...").clicked() {
                    self.pick_output_file();
                }
            });

            ui.add_space(8.0);

            // ── Format selector ──────────────────────────────────────
            if !self.valid_outputs.is_empty() {
                ui.horizontal(|ui| {
                    ui.label("Output format:");

                    // Copy to local to avoid borrow conflicts
                    let mut new_selection = self.selected_output;
                    let current_text = self
                        .selected_output
                        .map(|f| f.to_string())
                        .unwrap_or_default();

                    egui::ComboBox::from_id_salt("output_format_combo")
                        .selected_text(current_text)
                        .show_ui(ui, |ui| {
                            for &fmt in &self.valid_outputs {
                                let is_selected = new_selection == Some(fmt);
                                if ui.selectable_label(is_selected, fmt.to_string()).clicked() {
                                    new_selection = Some(fmt);
                                }
                            }
                        });

                    if new_selection != self.selected_output {
                        self.selected_output = new_selection;
                        self.update_output_path_extension();
                    }
                });
            }

            ui.add_space(8.0);

            // ── Options (category-dependent) ──────────────────────────
            if let Some(fmt) = self.detected_format {
                match fmt.category() {
                    Category::Image => {
                        ui.horizontal(|ui| {
                            ui.label(format!("Quality: {}", self.quality));
                            ui.add(
                                egui::Slider::new(&mut self.quality, 0..=100).text("JPEG quality"),
                            );
                        });
                    }
                    Category::Video => {
                        ui.horizontal(|ui| {
                            ui.label(format!("CRF: {}", self.crf));
                            ui.add(
                                egui::Slider::new(&mut self.crf, 0..=51)
                                    .text("lower = better quality"),
                            );
                        });
                    }
                    Category::Audio => {
                        ui.label("Audio output: WAV (decode only, pure Rust)");
                    }
                    Category::Document => {
                        ui.label("Document conversion (text-based)");
                    }
                }
            }

            ui.add_space(16.0);

            // ── Convert button ────────────────────────────────────────
            let can_convert = self.can_convert();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(can_convert, egui::Button::new("Convert"))
                    .clicked()
                {
                    self.start_conversion();
                }
                if self.converting {
                    ui.spinner();
                    ui.label("Converting...");
                }
            });

            // ── Status / log area ────────────────────────────────────
            ui.add_space(16.0);
            ui.separator();
            if !self.status.is_empty() {
                if self.converting {
                    ui.label(
                        egui::RichText::new(&self.status)
                            .color(egui::Color32::from_rgb(100, 160, 255)),
                    );
                } else if self.status.starts_with("Error") {
                    ui.label(
                        egui::RichText::new(&self.status)
                            .color(egui::Color32::from_rgb(220, 80, 80)),
                    );
                } else {
                    ui.label(
                        egui::RichText::new(&self.status)
                            .color(egui::Color32::from_rgb(60, 180, 80)),
                    );
                }
            }
        });
    }
}
