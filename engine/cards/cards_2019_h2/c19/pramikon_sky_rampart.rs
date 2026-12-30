// Generated from the card store by `just card header`: notes go below the end marker.
//! Pramikon, Sky Rampart {U}{R}{W}
//! Legendary Creature — Wall, 1/5
//!
//! Flying, defender
//! As Pramikon enters, choose left or right.
//! Each player may attack only the nearest opponent in the chosen direction and planeswalkers
//! controlled by that opponent.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SeatDirection;

/// "Each player may attack only the nearest opponent in [this] direction."
const fn nearest(direction: SeatDirection) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::AttackNearest(direction),
        when: When::AsUsual,
    }
}
static LEFT: RuleChange = nearest(SeatDirection::Left);
static RIGHT: RuleChange = nearest(SeatDirection::Right);

pub static CARD: CardDef = Printed::PramikonSkyRampart
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .anchors(&["left", "right"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::rule_change(&LEFT).anchored(0),
        Ability::rule_change(&RIGHT).anchored(1),
    ])
    .card();
