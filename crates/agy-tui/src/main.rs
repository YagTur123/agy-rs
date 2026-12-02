mod app;
mod ui;

use agy_core::{AgyClient, CoreConnection};
use anyhow::Result;
use app::{App, Mode};
use clap::{Parser, Subcommand};
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "agy-rs", about = "Lightweight Rust TUI for Antigravity language_server")]
struct Cli {
    #[arg(long, default_value_t = 45157)]
    port: u16,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Print connected core status
    Status,
    /// List available models and orchestrators
    Models,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let conn = CoreConnection::discover(cli.port).await?;
    let client = AgyClient::new(conn)?;

    match cli.command {
        Some(Commands::Status) => {
            let models = client.get_models().await?;
            println!(
                "Core: {} v{} on 127.0.0.1:{} ({} models)",
                client.connection().product_name,
                client.connection().app_version,
                client.connection().port,
                models.client_model_configs.len()
            );
            return Ok(());
        }
        Some(Commands::Models) => {
            let models = client.get_models().await?;
            println!("{:<6} {:<30} {:<24} {}", "TYPE", "LABEL", "ID", "QUOTA");
            for m in &models.client_model_configs {
                let kind = if m.is_orchestrator() { "ORCH" } else { "MODEL" };
                println!(
                    "{:<6} {:<30} {:<24} {}%",
                    kind,
                    m.label,
                    m.id(),
                    m.quota_percent()
                );
            }
            return Ok(());
        }
        None => {}
    }

    let models = client.get_models().await?.client_model_configs;
    let trajectories = client.list_trajectories().await.unwrap_or_default();
    let mut app = App::new(client, models, trajectories);

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_tui(&mut terminal, &mut app).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

async fn run_tui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(Duration::from_millis(120))? {
            if let Event::Key(key) = event::read()? {
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                    app.should_quit = true;
                    continue;
                }
                match app.mode {
                    Mode::ModelPicker => match key.code {
                        KeyCode::Esc => app.mode = Mode::Normal,
                        KeyCode::Down | KeyCode::Char('j') => app.next_picker(),
                        KeyCode::Up | KeyCode::Char('k') => app.prev_picker(),
                        KeyCode::Enter => {
                            app.active_model_idx = app.picker_idx;
                            app.mode = Mode::Normal;
                        }
                        _ => {}
                    },
                    Mode::Normal => {
                        if key.modifiers.contains(KeyModifiers::CONTROL) {
                            match key.code {
                                KeyCode::Char('m') => {
                                    app.picker_idx = app.active_model_idx;
                                    app.mode = Mode::ModelPicker;
                                }
                                KeyCode::Char('n') => {
                                    app.active_cascade_id = None;
                                    app.messages.clear();
                                    app.status = "New conversation".to_string();
                                }
                                KeyCode::Char('r') => app.refresh().await,
                                _ => {}
                            }
                        } else {
                            match key.code {
                                KeyCode::Enter => app.send_current_input().await,
                                KeyCode::Backspace => {
                                    app.input.pop();
                                }
                                KeyCode::PageUp => {
                                    app.scroll = app.scroll.saturating_sub(5);
                                }
                                KeyCode::PageDown => {
                                    app.scroll = app.scroll.saturating_add(5);
                                }
                                KeyCode::Char(c) => app.input.push(c),
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
