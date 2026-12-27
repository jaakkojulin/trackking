//! Trackking — a terminal music tracker in the spirit of Impulse Tracker.

mod app;
mod audio;
mod config;
mod csound;
mod engine;
mod export;
mod instrument;
mod midi;
mod song;
mod ui;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::Parser;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyboardEnhancementFlags, MouseEventKind,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::supports_keyboard_enhancement;

#[derive(Parser, Debug)]
#[command(
    version = env!("TRACKKING_VERSION"),
    about = "Terminal music tracker with sample, analog and FM instruments"
)]
struct Cli {
    /// Song file (.tkk) to open
    file: Option<PathBuf>,
    /// Render the song to a WAV or FLAC file, or export it as a Csound .csd, without the UI
    #[arg(long, value_name = "OUT")]
    render: Option<PathBuf>,
    /// Sample rate for --render
    #[arg(long, default_value_t = 48000)]
    rate: u32,
    /// Bit depth for --render (16, 24; WAV also 32 = float)
    #[arg(long, default_value_t = 24)]
    bits: u16,
    /// Colour theme to use (remembered once chosen in F12 Setup)
    #[arg(long, value_name = "NAME")]
    theme: Option<String>,
    /// List the available colour themes and exit
    #[arg(long)]
    list_themes: bool,
    /// Convert the song between .tkk and plain RON text (.ron) for inspection or editing, and
    /// exit. The output's extension picks the direction; `-` prints the RON text.
    #[arg(long, value_name = "OUT")]
    convert: Option<PathBuf>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.list_themes {
        let dir = ui::theme::themes_dir();
        let (themes, problems) = ui::theme::available(&dir);
        for t in &themes {
            match &t.path {
                Some(p) => println!("{}  ({})", t.palette.name, p.display()),
                None => println!("{}", t.palette.name),
            }
        }
        for p in problems {
            eprintln!("warning: {p}");
        }
        println!("\nOwn themes go in {} as *.theme files.", dir.display());
        return Ok(());
    }

    if let Some(out) = &cli.convert {
        let input = cli
            .file
            .as_ref()
            .context("--convert needs a song file to read")?;
        song::io::convert(input, out)?;
        if out.as_os_str() != "-" {
            eprintln!("wrote {}", out.display());
        }
        return Ok(());
    }

    let (song, path) = match &cli.file {
        Some(p) if p.exists() => (
            song::io::load(p).with_context(|| format!("loading {}", p.display()))?,
            Some(p.clone()),
        ),
        Some(p) if cli.render.is_some() => bail!("{} not found", p.display()),
        Some(p) => (song::Song::new(), Some(p.clone())),
        None => (song::Song::new(), None),
    };

    if let Some(out) = &cli.render {
        let format =
            export::Format::from_path(out).context("output must end in .wav, .flac or .csd")?;
        if !format.bit_depths().contains(&cli.bits) {
            bail!("unsupported bit depth {} for {:?}", cli.bits, format);
        }
        let opts = export::ExportOptions {
            path: out.clone(),
            format,
            bits: cli.bits,
            sample_rate: cli.rate,
            max_tail: 10.0,
        };
        let progress = export::Progress::default();
        let secs = export::export(Arc::new(song), &opts, &progress)?;
        if format == export::Format::Csound {
            println!(
                "exported {:.2}s to {} (render with: csound {})",
                secs,
                out.display(),
                out.display()
            );
        } else {
            println!("rendered {:.2}s to {}", secs, out.display());
        }
        return Ok(());
    }

    run_tui(song, path, cli.theme.as_deref())
}

fn run_tui(song: song::Song, path: Option<PathBuf>, theme: Option<&str>) -> Result<()> {
    let mut app = app::build(song, path);
    app.init_theme(theme);
    let mut terminal = ratatui::try_init().context("initialising terminal")?;
    let enhanced = supports_keyboard_enhancement().unwrap_or(false);
    if enhanced {
        let _ = execute!(
            std::io::stdout(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
            )
        );
        app.key_release = true;
    }
    let _ = execute!(std::io::stdout(), EnableMouseCapture);
    // stop mouse reporting even if we panic, before ratatui's hook restores the screen
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = execute!(std::io::stdout(), DisableMouseCapture);
        hook(info);
    }));

    let result = (|| -> Result<()> {
        while !app.quit {
            app.tick();
            terminal.draw(|f| ui::draw(f, &mut app))?;
            if event::poll(Duration::from_millis(16))? {
                // drain all pending events before redrawing
                loop {
                    match event::read()? {
                        Event::Key(k) => app.on_key(k),
                        Event::Mouse(m) => {
                            app.on_mouse(m);
                            // redraw first: the next mouse event needs this frame's layout
                            if !matches!(m.kind, MouseEventKind::Moved) {
                                break;
                            }
                        }
                        _ => {}
                    }
                    if app.quit || !event::poll(Duration::ZERO)? {
                        break;
                    }
                }
            }
        }
        Ok(())
    })();

    let _ = execute!(std::io::stdout(), DisableMouseCapture);
    if enhanced {
        let _ = execute!(std::io::stdout(), PopKeyboardEnhancementFlags);
    }
    ratatui::restore();
    result
}
