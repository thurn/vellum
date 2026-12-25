// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismantling Wave {2}{W}
//! Sorcery
//!
//! For each opponent, destroy up to one target artifact or enchantment that player controls.
//! Cycling {6}{W}{W} ({6}{W}{W}, Discard this card: Draw a card.)
//! When you cycle this card, destroy all artifacts and enchantments.
// End of the generated card header.
// Provisional (unread 534c46b81876, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DismantlingWave
    .abilities(&[
        Ability::spell()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .for_each_opponent(),
            )
            .effect(&destroy(target())),
        Ability::cycling(mana("{6}{W}{W}")),
        Ability::when_cycled(&destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ])))),
    ])
    .card();
