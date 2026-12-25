// Generated from the card store by `just card header`: notes go below the end marker.
//! Trumpeting Carnosaur {4}{R}{R}
//! Creature — Dinosaur, 7/6
//!
//! Trample
//! When this creature enters, discover 5.
//! {2}{R}, Discard this card: It deals 3 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(5));

pub static CARD: CardDef = Printed::TrumpetingCarnosaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&DISCOVER),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
