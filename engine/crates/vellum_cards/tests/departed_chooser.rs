//! A choice asked of a player who has left the game ([CR 800.4g]): "If an object requires a player
//! who has left the game to make a choice other than whether to pay a cost, the controller of the
//! object chooses another player to make that choice. If the original choice was to be made by an
//! opponent of the controller of the object, that player chooses another opponent if possible."
//!
//! `XMage` and Forge both ask the player who left, so no oracle plays this.
//!
//! [CR 800.4g]: https://yawgatog.com/resources/magic-rules/#R8004g

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{
    DecisionKind, GameFormat, P0, P1, P2, Pick, Player, Resolve, Scenario, TurnStep, Zone,
    advance_to,
};
use vellum_scenario::run;

const DAMOCLES: &str = names::DAMOCLES_BASE_SWORD_OF_KANG;
const BEARS: &str = names::GRIZZLY_BEARS;

/// Damocles Base eliminates player 2, so player 1 faces the villainous choice for them, not the
/// Vehicle's controller. The player who left loses no more life.
#[test]
fn another_opponent_faces_the_choice_of_a_player_the_damage_eliminated() {
    let scenario = Scenario::new("the villainous choice of a player who lost to the damage")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .life(P2, 5)
        .battlefield(P0, &[DAMOCLES, names::COLOSSAL_DREADMAW])
        .library(P0, &[names::ISLAND, names::SWAMP, names::PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(
            const {
                &[
                    Player(P0).activates(DAMOCLES, 1),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    Player(P0).passes(),
                    Player(P0).attacks_with(DAMOCLES),
                    Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    Player(P1).answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Player(P0).has_cards(Zone::Hand, 2),
                    Player(P1).life(40),
                    Player(P1).controls(BEARS, 1),
                    Player(P2).life(0),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
