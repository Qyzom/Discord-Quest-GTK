use std::process::ExitCode;

fn main() -> ExitCode {
    let headless = std::env::args()
        .skip(1)
        .any(|arg| matches!(arg.as_str(), "--scan" | "--quests" | "--run-quests"));
    if headless {
        return discord_quest_gtk::core::cli::run_scan();
    }

    discord_quest_gtk::ui::run();
    ExitCode::SUCCESS
}
