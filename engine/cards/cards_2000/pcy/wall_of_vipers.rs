// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Vipers {2}{B}
//! Creature — Snake Wall, 2/4
//!
//! Defender (This creature can't attack.)
//! {3}: Destroy this creature and target creature it's blocking. Any player may activate this
//! ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLOCKED_BY_THIS: TargetSpec = TargetSpec::permanent(Filter::All(&[
    creature(),
    Filter::InCombatWith(CombatSide::BlockedBy, &this()),
]));
const BOTH: Objects = Objects::And(&this(), &target());

pub static CARD: CardDef = Printed::WallOfVipers
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .any_player()
        .target(&BLOCKED_BY_THIS)
        .effect(&destroy(BOTH))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
