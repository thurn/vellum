// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinmaw Stormbrood {5}{W}
//! Creature — Dragon, 5/4
//!
//! Flying
//! When this creature enters, you gain 5 life.
//!
//! Charring Bite {1}{R}
//! Sorcery — Omen
//!
//! Charring Bite deals 5 damage to target creature without flying. (Then shuffle this card into its
//! owner's library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwinmawStormbrood,
    PrintedShape::TwinmawStormbrood,
    &[
        Printed::TwinmawStormbrood
            .keywords(Keywords::FLYING)
            .abilities(&[when_enters(&gain_life(you(), 5))]),
        Printed::CharringBite.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            })]),
    ],
);
