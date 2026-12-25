// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Iconoclast {3}{W}
//! Creature — Cat Monk, 3/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, destroy target enchantment
//! creature an opponent controls.
// End of the generated card header.
// Provisional (unread 76e1060a9d44, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninIconoclast
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
