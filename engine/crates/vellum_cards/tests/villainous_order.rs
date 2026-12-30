//! The order in which the controllers of several creatures face a villainous choice about each
//! ([CR 608.2f]): "APNAP order is used to make the primary determination of the order of those
//! actions. Secondarily, if the action is to be taken on both a player and an object they control
//! or on multiple objects controlled by the same player, the player who controls the resolving
//! spell or ability chooses the relative order of those actions."
//!
//! `XMage` and Forge both go through the targets in the order they were chosen and ask nobody
//! for an order, so no oracle plays this.
//!
//! [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{
    DecisionKind, GameFormat, P0, P1, P2, Pick, Player, Resolve, Scenario, TurnStep,
};
use vellum_scenario::run;

const FAMILY: &str = names::HUNTED_BY_THE_FAMILY;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const OGRE: &str = names::GRAY_OGRE;

/// The third player's creature is targeted first, and they choose last all the same. The
/// spell's controller puts the second of the second player's creatures before the first.
#[test]
fn one_opponent_chooses_for_all_their_creatures_before_the_next_opponent() {
    let scenario = Scenario::new("the order of several creatures' villainous choices")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[names::ISLAND; 7])
        .hand(P0, &[FAMILY])
        .battlefield(P1, &[BEARS, GIANT])
        .battlefield(P2, &[OGRE])
        .actions(
            const {
                &[
                    Player(P0).casts(FAMILY),
                    Player(P0).target_count(3),
                    Player(P0).targets(OGRE),
                    Player(P0).targets(BEARS),
                    Resolve,
                    Player(P0).picks(GIANT),
                    Player(P1).answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    Player(P1).answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Player(P2).answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Player(P1).pt(GIANT, 1, 1),
                    Player(P1).pt(BEARS, 2, 2),
                    Player(P0).controls(GIANT, 0),
                    Player(P0).controls(BEARS, 1),
                    Player(P0).controls(OGRE, 1),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
