// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundermaw Hellkite {3}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature enters, it deals 1 damage to each creature with flying your opponents
//! control. Tap those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundermawHellkite
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[when_enters(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::Fixed(1),
        },
        Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::Keywords(Keywords::FLYING),
        ]))),
    ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
