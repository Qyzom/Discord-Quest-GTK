use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args().skip(1).any(|arg| arg == "--scan") {
        return discord_quest_gtk::core::cli::run_scan();
    }

    discord_quest_gtk::ui::run();
    ExitCode::SUCCESS
}
