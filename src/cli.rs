use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "file-convert",
    about = "A local CLI file converter for images, audio, documents, and video",
    version,
    after_help = "Use 'file-convert list' to see all supported conversions."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Convert a file from one format to another
    Convert {
        /// Input file path
        #[arg(short, long)]
        input: PathBuf,

        /// Output file path
        #[arg(short, long)]
        output: PathBuf,

        /// Override input format (detected from extension by default)
        #[arg(short, long)]
        from: Option<String>,

        /// Override output format (detected from extension by default)
        #[arg(short, long)]
        to: Option<String>,

        /// Quality for images (0-100) or audio bitrate hint
        #[arg(short, long)]
        quality: Option<u8>,

        /// CRF value for video encoding (lower = better quality, default 23)
        #[arg(long)]
        crf: Option<u32>,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// List all supported conversions
    List,
}
