//! System tray (StatusNotifierItem) integration via `ksni`.
//!
//! Runs on its own D-Bus thread and forwards user actions to the GTK main loop
//! through [`crate::ui::Event::Tray`].

use std::sync::mpsc::Sender;

use ksni::menu::StandardItem;
use ksni::{MenuItem, Tray, TrayService};

use crate::core::i18n::{self, Lang};
use crate::ui::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ToggleWindow,
    RunQuests,
    Quit,
}

pub struct QuestTray {
    lang: Lang,
    events: Sender<Event>,
}

impl QuestTray {
    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
    }
}

impl Tray for QuestTray {
    fn id(&self) -> String {
        "io.github.qyzom.DiscordQuestGtk".to_string()
    }

    fn icon_name(&self) -> String {
        "starred-symbolic".to_string()
    }

    fn title(&self) -> String {
        "QQuests".to_string()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.events.send(Event::Tray(TrayAction::ToggleWindow));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: i18n::tray_show_hide(self.lang).to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.events.send(Event::Tray(TrayAction::ToggleWindow));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: i18n::tray_run_quests(self.lang).to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.events.send(Event::Tray(TrayAction::RunQuests));
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: i18n::tray_quit(self.lang).to_string(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.events.send(Event::Tray(TrayAction::Quit));
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn spawn(lang: Lang, events: Sender<Event>) -> Option<ksni::Handle<QuestTray>> {
    let service = TrayService::new(QuestTray { lang, events });
    let handle = service.handle();
    service.spawn();
    Some(handle)
}
