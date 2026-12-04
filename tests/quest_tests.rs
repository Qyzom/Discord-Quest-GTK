//! Quest model tests: task selection, expiry, rewards and the RFC 3339 parser.

use discord_quest_gtk::core::quest::{parse_rfc3339, Quest, QuestFeed, Strategy};

fn quest_with(tasks: &str, expires_at: &str) -> Quest {
    let json = format!(
        r#"{{
            "id": "1",
            "config": {{
                "id": "1",
                "config_version": 2,
                "starts_at": "2026-11-25T04:00:00+00:00",
                "expires_at": "{expires_at}",
                "application": {{ "id": "1461154307171811401", "name": "Arknights: Endfield" }},
                "messages": {{ "quest_name": "RE-Factor: Gilberta", "game_title": "Arknights: Endfield" }},
                "task_config_v2": {{ "tasks": {tasks} }},
                "rewards_config": {{
                    "rewards": [{{
                        "type": 4,
                        "messages": {{ "name": "700 Orbs" }},
                        "orb_quantity": 700
                    }}]
                }}
            }},
            "traffic_metadata_sealed": "sealed",
            "preview": false
        }}"#
    );
    serde_json::from_str(&json).expect("quest fixture")
}

#[test]
fn desktop_quest_selects_desktop_task() {
    let quest = quest_with(
        r#"{
            "PLAY_ON_DESKTOP": { "type": "PLAY_ON_DESKTOP", "target": 900, "applications": [{ "id": "1" }] },
            "PLAY_ON_PLAYSTATION": { "type": "PLAY_ON_PLAYSTATION", "target": 900 }
        }"#,
        "2026-12-08T04:00:00+00:00",
    );
    let choice = quest.best_task().expect("task");
    assert_eq!(choice.name, "PLAY_ON_DESKTOP");
    assert_eq!(choice.strategy, Strategy::Desktop);
    assert_eq!(choice.target, 900.0);
    assert_eq!(choice.application_id, "1");
}

#[test]
fn video_is_preferred_over_desktop() {
    let quest = quest_with(
        r#"{
            "PLAY_ON_DESKTOP": { "type": "PLAY_ON_DESKTOP", "target": 900 },
            "WATCH_VIDEO": { "type": "WATCH_VIDEO", "target": 120 }
        }"#,
        "2026-12-08T04:00:00+00:00",
    );
    let choice = quest.best_task().expect("task");
    assert_eq!(choice.name, "WATCH_VIDEO");
    assert_eq!(choice.strategy, Strategy::Video);
}

#[test]
fn console_only_quest_is_reported_unsupported() {
    let quest = quest_with(
        r#"{ "PLAY_ON_XBOX": { "type": "PLAY_ON_XBOX", "target": 900 } }"#,
        "2026-12-08T04:00:00+00:00",
    );
    let choice = quest.best_task().expect("task");
    assert!(!choice.strategy.is_supported());
    assert!(matches!(choice.strategy, Strategy::Unsupported(_)));
}

#[test]
fn expiry_is_compared_against_the_supplied_clock() {
    let quest = quest_with(
        r#"{ "PLAY_ON_DESKTOP": { "type": "PLAY_ON_DESKTOP", "target": 900 } }"#,
        "2026-12-08T04:00:00+00:00",
    );
    let expires = parse_rfc3339("2026-12-08T04:00:00+00:00").unwrap();
    assert!(!quest.is_expired_at(expires - 1));
    assert!(quest.is_expired_at(expires));
}

#[test]
fn reward_and_name_come_from_messages() {
    let quest = quest_with(
        r#"{ "PLAY_ON_DESKTOP": { "type": "PLAY_ON_DESKTOP", "target": 900 } }"#,
        "2026-12-08T04:00:00+00:00",
    );
    assert_eq!(quest.display_name(), "RE-Factor: Gilberta");
    assert_eq!(quest.game_title(), "Arknights: Endfield");
    assert_eq!(quest.reward_name().as_deref(), Some("700 Orbs"));
}

#[test]
fn feed_parses_the_top_level_envelope() {
    let feed: QuestFeed = serde_json::from_str(
        r#"{
            "quests": [],
            "excluded_quests": [{ "id": "2" }],
            "quest_access_suspended_until": null,
            "quest_enrollment_blocked_until": "2026-12-03T00:00:00+00:00"
        }"#,
    )
    .expect("feed");
    assert!(feed.quests.is_empty());
    assert_eq!(feed.excluded_quests.len(), 1);
    assert!(feed.quest_enrollment_blocked_until.is_some());
}

#[test]
fn stream_on_desktop_is_supported_and_achievement_is_count_based() {
    let stream_quest = quest_with(
        r#"{ "STREAM_ON_DESKTOP": { "type": "STREAM_ON_DESKTOP", "target": 900 } }"#,
        "2026-12-08T04:00:00.123456+00:00",
    );
    let choice = stream_quest.best_task().expect("task");
    assert_eq!(choice.strategy, Strategy::Stream);
    assert!(choice.strategy.is_supported());
    assert!(!choice.is_count_based);

    let ach_quest = quest_with(
        r#"{ "ACHIEVEMENT_IN_ACTIVITY": { "type": "ACHIEVEMENT_IN_ACTIVITY", "target": 1 } }"#,
        "2026-12-08T04:00:00.000Z",
    );
    let ach_choice = ach_quest.best_task().expect("ach");
    assert_eq!(ach_choice.strategy, Strategy::Activity);
    assert!(ach_choice.is_count_based);
}

#[test]
fn parse_rfc3339_accepts_fractional_seconds() {
    assert_eq!(
        parse_rfc3339("2026-12-08T04:00:00.000Z"),
        Some(1_796_702_400)
    );
    assert_eq!(
        parse_rfc3339("2026-12-08T07:00:00.123456+03:00"),
        Some(1_796_702_400)
    );
}

#[test]
fn reward_falls_back_to_orb_quantity() {
    let json = r#"{
        "id": "2",
        "config": {
            "id": "2",
            "config_version": 2,
            "starts_at": "2026-11-25T04:00:00+00:00",
            "expires_at": "2026-12-08T04:00:00+00:00",
            "application": { "id": "1", "name": "Test Game" },
            "messages": {},
            "task_config_v2": { "tasks": {} },
            "rewards_config": {
                "rewards": [{ "type": 4, "messages": {}, "orb_quantity": 500 }]
            }
        }
    }"#;
    let quest: Quest = serde_json::from_str(json).expect("orb quest");
    assert_eq!(quest.reward_name().as_deref(), Some("500 Orbs"));
}
