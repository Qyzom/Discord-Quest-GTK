use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| matches!(arg.as_str(), "-h" | "--help")) {
        discord_quest_gtk::core::cli::print_help();
        return ExitCode::SUCCESS;
    }
    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "-V" | "--version"))
    {
        println!("discord-quest-gtk {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let headless = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--scan" | "--quests" | "--run-quests"));
    if headless {
        return discord_quest_gtk::core::cli::run_scan();
    }

    discord_quest_gtk::ui::run();
    ExitCode::SUCCESS
}
