// Generated from the card store by `just card header`: notes go below the end marker.
//! Swordsworn Cavalier {1}{W}
//! Creature — Human Knight, 3/1
//!
//! This creature has first strike as long as another Knight entered the battlefield under your
//! control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_KNIGHT: Filter = Filter::Subtype(Subtype::Knight);

static ANOTHER_KNIGHT_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &A_KNIGHT,
    another: true,
};

pub static CARD: CardDef = Printed::SwordswornCavalier
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(ANOTHER_KNIGHT_ENTERED),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
