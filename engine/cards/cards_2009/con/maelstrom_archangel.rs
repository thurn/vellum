// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Archangel {W}{U}{B}{R}{G}
//! Creature — Angel, 5/5
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may cast a spell from your hand
//! without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaelstromArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may_cast_free(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
