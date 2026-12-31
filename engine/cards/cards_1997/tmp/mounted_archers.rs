// Generated from the card store by `just card header`: notes go below the end marker.
//! Mounted Archers {3}{W}
//! Creature — Human Soldier Archer, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! {W}: This creature can block an additional creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MountedArchers
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlockAdditional(this(), 1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
