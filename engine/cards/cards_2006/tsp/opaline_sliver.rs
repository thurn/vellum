// Generated from the card store by `just card header`: notes go below the end marker.
//! Opaline Sliver {1}{W}{U}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "Whenever this permanent becomes the target of a spell an opponent controls,
//! you may draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalineSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL.whose(Players::EachOpponent))
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
