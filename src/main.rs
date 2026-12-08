//! GitHub Actions Editor
//!
//! A desktop GUI application for editing GitHub Actions workflows with:
//! - Visual workflow editing using desktop UI metaphors
//! - Marketplace discovery with fuzzy search
//! - GitHub authentication integration
//! - Caching for action metadata and versions

mod app;
mod cache;
mod github;
mod models;
mod ui;
mod updates;

use app::App;
use iced::Size;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn print_cli_help() {
    println!(
        "github-actions-editor {} — desktop GUI for GitHub Actions workflows\n\n\
         Usage: github-actions-editor [OPTIONS]\n\n\
         Options:\n  -h, --help     Print help\n  -V, --version  Print version",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_cli_help();
        return Ok(());
    }

    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "Starting GitHub Actions Editor"
    );
    let _ = updates::essentials();

    iced::application("GitHub Actions Editor", App::update, App::view)
        .subscription(App::subscription)
        .window_size(Size::new(1400.0, 900.0))
        .run_with(App::new)
}