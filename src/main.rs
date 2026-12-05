use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args()
        .skip(1)
        .any(|arg| matches!(arg.as_str(), "-V" | "--version"))
    {
        println!("discord-quest-gtk {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    discord_quest_gtk::ui::run();
    ExitCode::SUCCESS
}
