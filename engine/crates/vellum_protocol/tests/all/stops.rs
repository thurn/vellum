use vellum_card::TurnStep;
use vellum_protocol::protocol::{StepSet, StopsSetting};

/// The stops a player sets travel to the session, and into their saved settings, as lists of
/// steps in turn order, and a list in any order reads back as the same set.
#[test]
fn step_stops_cross_the_wire_as_lists_of_steps_in_turn_order() {
    let json = serde_json::to_value(StopsSetting::SMART).unwrap();
    assert_eq!(
        json["yours"],
        serde_json::json!([
            "precombatMain",
            "declareAttackers",
            "declareBlockers",
            "postcombatMain"
        ])
    );
    assert_eq!(
        serde_json::from_value::<StopsSetting>(json).unwrap(),
        StopsSetting::SMART
    );

    let shuffled: StopsSetting =
        serde_json::from_str(r#"{ "yours": ["end", "upkeep"], "theirs": [] }"#).unwrap();
    assert_eq!(
        shuffled.yours,
        StepSet::of(&[TurnStep::Upkeep, TurnStep::End])
    );
    assert_eq!(shuffled.theirs, StepSet::NONE);
    assert!(shuffled.step_stops().own.has(TurnStep::End));
}
