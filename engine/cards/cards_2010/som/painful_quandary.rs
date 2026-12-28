// Generated from the card store by `just card header`: notes go below the end marker.
//! Painful Quandary {3}{B}{B}
//! Enchantment
//!
//! Whenever an opponent casts a spell, that player loses 5 life unless they discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainfulQuandary
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&unless(
            &lose_life(that_player(), 5),
            that_player(),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
