// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullknocker Ogre {3}{R}
//! Creature — Ogre, 4/3
//!
//! Whenever this creature deals damage to an opponent, that player discards a card at random. If
//! the player does, they draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullknockerOgre
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&sequence(&[
            discard_at_random(that_player(), Amount::Fixed(1)),
            if_then(Condition::Did, &draw(that_player(), 1)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
