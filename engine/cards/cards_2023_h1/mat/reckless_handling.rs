// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Handling {1}{R}
//! Sorcery
//!
//! Search your library for an artifact card, reveal it, put it into your hand, shuffle, then
//! discard a card at random. If an artifact card was discarded this way, Reckless Handling deals 2
//! damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessHandling
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Types(Types::ARTIFACT), Found::RevealToHand),
        discard_at_random(you(), Amount::Fixed(1)),
        if_then(
            Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
