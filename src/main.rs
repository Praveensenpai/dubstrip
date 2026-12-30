mod ai;
mod config;
mod decide;
mod gemini;
mod notify;
mod probe;
mod remux;
mod safety;
mod sweep;
mod ui;

const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/dubstrip",
    "dubstrip",
    env!("CARGO_PKG_VERSION"),
    "DUBSTRIP_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "dubstrip-x86_64-unknown-linux-gnu.tar.gz",
));

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "dubstrip")]
#[command(author = "Praveensenpai <pvnt20@gmail.com>")]
#[command(version)]
#[command(about = "Autonomous, AI-augmented zero-loss dub stripper for movies & series", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect audio streams, detected film origin, and planned actions without touching file
    Inspect {
        /// Path to video file
        path: PathBuf,
    },
    /// Strip unwanted dub audio from a video file
    Strip {
        /// Path to video file
        path: PathBuf,

        /// Automatically proceed without interactive confirmation
        #[arg(short = 'y', long = "yes", alias = "auto")]
        auto: bool,

        /// Only preview changes and space savings without modifying file
        #[arg(long)]
        dry_run: bool,

        /// Skip safety settling check for completed local files
        #[arg(long)]
        force: bool,

        /// Suppress the per-file Telegram notification (caller aggregates)
        #[arg(short = 'q', long)]
        quiet: bool,

        /// Treat as anime: keep only Japanese audio, never preserve Multi
        #[arg(long)]
        anime: bool,
    },
    /// Sweep a directory and strip unwanted dub audio across all media files
    Sweep {
        /// Path to folder to sweep
        path: PathBuf,

        /// Automatically proceed without interactive confirmation
        #[arg(short = 'y', long = "yes", alias = "auto")]
        auto: bool,

        /// Only preview changes and space savings without modifying files
        #[arg(long)]
        dry_run: bool,

        /// Suppress the aggregate Telegram notification
        #[arg(short = 'q', long)]
        quiet: bool,

        /// Treat as anime: keep only Japanese audio, never preserve Multi
        #[arg(long)]
        anime: bool,
    },
    /// Configure Google Gemini API key and persistent settings
    Config {
        /// Store DeepSeek URL endpoint (defaults to http://mochi:4000/v1/chat/completions)
        #[arg(long)]
        set_deepseek_url: Option<String>,

        /// Store DeepSeek model (defaults to v4.1flash)
        #[arg(long)]
        set_deepseek_model: Option<String>,

        /// Store DeepSeek API key (defaults to dseeker)
        #[arg(long)]
        set_deepseek_key: Option<String>,

        /// Enable or disable DeepSeek as primary AI provider
        #[arg(long)]
        enable_deepseek: Option<bool>,

        /// Store Gemini API key persistently in ~/.config/dubstrip/config.toml
        #[arg(long)]
        set_key: Option<String>,

        /// Preferred Gemini model (defaults to gemini-3.1-flash-lite)
        #[arg(long)]
        set_model: Option<String>,
    },
    /// Check GitHub Releases and update dubstrip to the latest version
    Update {
        /// Skip confirmation prompt and install immediately
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if matches!(cli.command, Commands::Update { .. }) {
        if let Commands::Update { yes } = cli.command {
            return koushin::run_update_cli(&UPDATE, yes).map_err(|e| anyhow::anyhow!(e));
        }
    }
    let update_rx = koushin::spawn_background_check(&UPDATE);

    let res = match cli.command {
        Commands::Inspect { path } => handle_inspect(&path),
        Commands::Strip {
            path,
            auto,
            dry_run,
            force,
            quiet,
            anime,
        } => handle_strip(&path, auto, dry_run, force, quiet, anime),
        Commands::Sweep {
            path,
            auto,
            dry_run,
            quiet,
            anime,
        } => sweep::handle_sweep(&path, auto, dry_run, quiet, anime),
        Commands::Config {
            set_deepseek_url,
            set_deepseek_model,
            set_deepseek_key,
            enable_deepseek,
            set_key,
            set_model,
        } => handle_config(
            set_deepseek_url,
            set_deepseek_model,
            set_deepseek_key,
            enable_deepseek,
            set_key,
            set_model,
        ),
        Commands::Update { .. } => Ok(()),
    };
    koushin::report_if_ready(&UPDATE, update_rx);
    res
}

fn print_config_status() {
    println!("\n  {} DubStrip Configuration Status", "⚙️".cyan().bold());
    println!("  {}", "─".repeat(50).dimmed());
    println!("  {}", "PRIMARY PROVIDER: DeepSeek".bold().bright_blue());
    let ds_status = if config::is_deepseek_enabled() {
        "Enabled".green()
    } else {
        "Disabled".yellow()
    };
    println!("  • Status:         {ds_status}");
    println!("  • DeepSeek URL:   {}", config::get_deepseek_url().cyan());
    println!(
        "  • DeepSeek Model: {}",
        config::get_deepseek_model().cyan()
    );
    let ds_key = config::get_deepseek_key();
    let masked_ds = if ds_key.len() > 6 {
        format!("{}...{}", &ds_key[..3], &ds_key[ds_key.len() - 3..])
    } else {
        "******".to_string()
    };
    println!("  • DeepSeek Key:   {}", masked_ds.dimmed());
    println!(
        "\n  {}",
        "SECONDARY FALLBACK: Google Gemini".bold().bright_magenta()
    );
    match config::get_or_prompt_gemini_key(false) {
        Some(key) if key.len() > 8 => {
            println!(
                "  • Gemini API Key: {}",
                format!("{}...{}", &key[..4], &key[key.len() - 4..]).green()
            );
        }
        Some(_) => println!("  • Gemini API Key: {}", "****".green()),
        None => println!(
            "  • Gemini API Key: {}",
            "Not set (optional secondary fallback)".dimmed()
        ),
    }
    println!(
        "  • Gemini Model:   {}\n",
        config::get_gemini_model().cyan()
    );
}

fn handle_config(
    set_deepseek_url: Option<String>,
    set_deepseek_model: Option<String>,
    set_deepseek_key: Option<String>,
    enable_deepseek: Option<bool>,
    set_key: Option<String>,
    set_model: Option<String>,
) -> Result<()> {
    let has_updates = set_deepseek_url.is_some()
        || set_deepseek_model.is_some()
        || set_deepseek_key.is_some()
        || enable_deepseek.is_some()
        || set_key.is_some()
        || set_model.is_some();
    if !has_updates {
        print_config_status();
        return Ok(());
    }
    let mut cfg = config::load_config();
    if let Some(url) = set_deepseek_url {
        cfg.deepseek_url = Some(url.trim().to_string());
    }
    if let Some(model) = set_deepseek_model {
        cfg.deepseek_model = Some(model.trim().to_string());
    }
    if let Some(key) = set_deepseek_key {
        cfg.deepseek_api_key = Some(key.trim().to_string());
    }
    if let Some(enabled) = enable_deepseek {
        cfg.enable_deepseek = Some(enabled);
    }
    if let Some(key) = set_key {
        cfg.gemini_api_key = Some(key.trim().to_string());
    }
    if let Some(model) = set_model {
        cfg.gemini_model = Some(model.trim().to_string());
    }
    config::save_config(&cfg)?;
    println!(
        "\n  {} Saved configuration to ~/.config/dubstrip/config.toml\n",
        "✔".green().bold()
    );
    Ok(())
}

fn handle_inspect(path: &Path) -> Result<()> {
    let media = probe::probe_file(path)?;
    let stream_langs: Vec<String> = media
        .audio_streams
        .iter()
        .map(|s| s.language.clone())
        .collect();
    let origin = ai::resolve_film_origin(path, &stream_langs, true)?;
    let decisions = decide::evaluate_audio_streams(&media, &origin);

    ui::render_inspection_table(&media, &origin, &decisions);
    Ok(())
}

fn report_no_strip(
    path: &Path,
    origin: &ai::FilmOrigin,
    decisions: &[ui::TrackDecision],
    size_bytes: u64,
    quiet: bool,
) {
    let filename = path
        .file_name()
        .map_or_else(|| "File".to_string(), |s| s.to_string_lossy().into_owned());
    let origin_desc = format!(
        "{} [{}% confident] (via {})",
        origin.native_lang_name, origin.confidence, origin.source
    );
    if !origin.is_confident() {
        println!(
            "\n  {} {} preserved with all audio tracks (origin confidence {}% < 80% — kept Multi).\n",
            "✔".green().bold(),
            filename.cyan(),
            origin.confidence
        );
        notify::notify_preserved_multi(&origin.title, &origin_desc, decisions, size_bytes, quiet);
    } else {
        println!(
            "\n  {} {} is already clean (only native {} audio present).\n",
            "✔".green().bold(),
            filename.cyan(),
            origin.native_lang_name.bold()
        );
    }
}

fn execute_remux_and_notify(
    path: &Path,
    origin: &ai::FilmOrigin,
    decisions: &[ui::TrackDecision],
    size_bytes: u64,
    strip_count: usize,
    auto: bool,
    quiet: bool,
) -> Result<()> {
    let keep_indices = ui::prompt_confirmation(decisions, auto)?;
    println!("  {} Remuxing losslessly (stream-copy)...", "▶".cyan());
    let saved = remux::remux_lossless(path, &keep_indices)?;
    println!(
        "  {} Successfully stripped {} dubs! Reclaimed: {}\n",
        "✔".green().bold(),
        strip_count.to_string().cyan().bold(),
        remux::format_bytes(saved).green().bold()
    );
    let origin_desc = format!(
        "{} [{}% confident] (via {})",
        origin.native_lang_name, origin.confidence, origin.source
    );
    notify::notify_strip(
        &origin.title,
        &origin_desc,
        decisions,
        size_bytes,
        saved,
        quiet,
    );
    Ok(())
}

fn handle_strip(
    path: &Path,
    auto: bool,
    dry_run: bool,
    force: bool,
    quiet: bool,
    anime: bool,
) -> Result<()> {
    if !safety::is_file_safe_and_complete(path, force)? {
        println!(
            "  {} Skipping {}: File is downloading, active, or incomplete.",
            "⏳".yellow(),
            path.display().to_string().cyan()
        );
        return Ok(());
    }
    let media = probe::probe_file(path)?;
    let stream_langs: Vec<String> = media
        .audio_streams
        .iter()
        .map(|s| s.language.clone())
        .collect();
    let origin = ai::resolve_film_origin(path, &stream_langs, !auto)?;
    let origin = if anime {
        ai::force_japanese(origin, &stream_langs)
    } else {
        origin
    };
    let decisions = decide::evaluate_audio_streams(&media, &origin);
    ui::render_inspection_table(&media, &origin, &decisions);
    let strip_count = decisions
        .iter()
        .filter(|d| d.action == ui::Action::Strip)
        .count();
    if strip_count == 0 {
        report_no_strip(path, &origin, &decisions, media.size_bytes, quiet);
        return Ok(());
    }
    if dry_run {
        println!(
            "\n  [Dry-run] Would strip {} audio tracks losslessly.",
            strip_count.to_string().bold()
        );
        return Ok(());
    }
    execute_remux_and_notify(
        path,
        &origin,
        &decisions,
        media.size_bytes,
        strip_count,
        auto,
        quiet,
    )
}
