// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptive Stormbrood {4}{G}
//! Creature — Dragon, 3/3
//!
//! Flying
//! When this creature enters, destroy up to one target artifact or enchantment.
//!
//! Petty Revenge {1}{B}
//! Sorcery — Omen
//!
//! Destroy target creature with power 3 or less. (Then shuffle this card into its owner's library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DisruptiveStormbrood,
    PrintedShape::DisruptiveStormbrood,
    &[
        Printed::DisruptiveStormbrood
            .keywords(Keywords::FLYING)
            .abilities(&[
                when_enters(&destroy(target())).target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                )),
            ]),
        Printed::PettyRevenge.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::Number(3)),
                ]),
            ))
            .effect(&destroy(target()))]),
    ],
);
