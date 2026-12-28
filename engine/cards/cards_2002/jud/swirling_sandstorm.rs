// Generated from the card store by `just card header`: notes go below the end marker.
//! Swirling Sandstorm {3}{R}
//! Sorcery
//!
//! Threshold — Swirling Sandstorm deals 5 damage to each creature without flying if there are seven
//! or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwirlingSandstorm
    .abilities(&[Ability::spell().effect(&if_then(
        Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ),
        &Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(5),
        },
    ))])
    .wordings(&[Wording::of(0).says_condition_last()])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
