// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl's Sledge {5}{R}{R}
//! Sorcery
//!
//! Kamahl's Sledge deals 4 damage to target creature.
//! Threshold — If there are seven or more cards in your graveyard, instead Kamahl's Sledge deals 4
//! damage to that creature and 4 damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::KamahlsSledge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            THRESHOLD,
            &Effect::DealDamage {
                to: Recipients::Both(controller_of(target()), target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
