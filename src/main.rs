mod app;
mod audio_conv;
mod convert;
mod detect;
mod doc_conv;
mod format;
mod image_conv;
mod video_conv;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([720.0, 520.0])
            .with_min_inner_size([500.0, 400.0])
            .with_title("File Converter"),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "File Converter",
        native_options,
        Box::new(|cc| Ok(Box::new(app::FileConverterApp::new(cc)))),
    )
}
