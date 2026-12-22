//! The live targeting arrow tone (`ShapeBody::Pick::aim`) emitted by `vellum_view` while a
//! player picks targets: red (`HostileTarget`) for harmful effects, green (`FriendlyTarget`)
//! for buffs and beneficial effects, and `None` (cyan) for non-target or neutral picks.

use crate::play::Play;
use vellum_cards::names::{
    CRYSTAL_SPRAY, FOREST, GIANT_GROWTH, ISLAND, LIGHTNING_BOLT, LIGHTNING_GREAVES, MONSTROUS_RAGE,
    MOUNTAIN, ORNITHOPTER, PACIFISM, PLAINS, SWORDS_TO_PLOWSHARES, TUNDRA, WASTELAND,
};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::prompt::{Purpose, ShapeBody};
use vellum_session::protocol::Candidate;
use vellum_session::script::Arrow;

fn aim_of(play: &Play) -> Option<Arrow> {
    let ShapeBody::Pick { aim, .. } = &play.decision().prompt.body else {
        panic!(
            "expected ShapeBody::Pick, got {:?}",
            play.decision().prompt.body
        );
    };
    *aim
}

#[test]
fn wasteland_destroy_target_prompt_emits_hostile_aim() {
    const SCENARIO: Scenario = Scenario::new("wasteland-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(WASTELAND)])
        .permanents(P1, &[Permanent::new(TUNDRA)])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4]);

    let mut play = Play::scenario(&SCENARIO);
    assert_eq!(aim_of(&play), None, "priority pick has no target aim tone");
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(
        aim_of(&play),
        Some(Arrow::HostileTarget),
        "Wasteland's destroy ability emits a red hostile aiming arrow"
    );
}

#[test]
fn damage_and_exile_target_prompts_emit_hostile_aim() {
    const BOLT: Scenario = Scenario::new("bolt-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(MOUNTAIN)])
        .permanents(P1, &[Permanent::new(ORNITHOPTER)])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[MOUNTAIN; 4])
        .library(P1, &[MOUNTAIN; 4]);
    const SWORDS: Scenario = Scenario::new("swords-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(PLAINS)])
        .permanents(P1, &[Permanent::new(ORNITHOPTER)])
        .hand(P0, &[SWORDS_TO_PLOWSHARES])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4]);

    let mut play = Play::scenario(&BOLT);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(aim_of(&play), Some(Arrow::HostileTarget));

    let mut play = Play::scenario(&SWORDS);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(aim_of(&play), Some(Arrow::HostileTarget));
}

#[test]
fn buff_and_equip_target_prompts_emit_friendly_aim() {
    const GROWTH: Scenario = Scenario::new("growth-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(FOREST), Permanent::new(ORNITHOPTER)])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .hand(P0, &[GIANT_GROWTH]);
    const RAGE: Scenario = Scenario::new("rage-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(MOUNTAIN), Permanent::new(ORNITHOPTER)])
        .library(P0, &[MOUNTAIN; 4])
        .library(P1, &[MOUNTAIN; 4])
        .hand(P0, &[MONSTROUS_RAGE]);
    const GREAVES: Scenario = Scenario::new("greaves-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(LIGHTNING_GREAVES),
                Permanent::new(ORNITHOPTER),
            ],
        )
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4]);

    let mut play = Play::scenario(&GROWTH);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(
        aim_of(&play),
        Some(Arrow::FriendlyTarget),
        "Giant Growth emits a green beneficial aiming arrow"
    );

    let mut play = Play::scenario(&RAGE);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(
        aim_of(&play),
        Some(Arrow::FriendlyTarget),
        "Monstrous Rage emits a green beneficial aiming arrow"
    );

    let mut play = Play::scenario(&GREAVES);
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(
        aim_of(&play),
        Some(Arrow::FriendlyTarget),
        "Equipping Lightning Greaves emits a green beneficial aiming arrow"
    );
}

#[test]
fn harmful_aura_target_prompt_emits_hostile_aim() {
    const AURA: Scenario = Scenario::new("pacifism-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(PLAINS), Permanent::new(PLAINS)])
        .permanents(P1, &[Permanent::new(ORNITHOPTER)])
        .hand(P0, &[PACIFISM])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4]);

    let mut play = Play::scenario(&AURA);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(
        aim_of(&play),
        Some(Arrow::HostileTarget),
        "Pacifism's restricting static ability emits a red hostile aiming arrow"
    );
}

#[test]
fn neutral_target_prompt_falls_back_to_none() {
    const NEUTRAL: Scenario = Scenario::new("neutral-aim")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .permanents(P1, &[Permanent::new(TUNDRA)])
        .hand(P0, &[CRYSTAL_SPRAY])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);

    let mut play = Play::scenario(&NEUTRAL);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert_eq!(
        aim_of(&play),
        None,
        "Crystal Spray's text-changing effect is neutral and falls back to cyan"
    );
}
