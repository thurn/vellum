// Generated from the card store by `just card header`: notes go below the end marker.
//! Lys Alana Bowmaster {2}{G}
//! Creature — Elf Archer, 2/2
//!
//! Reach
//! Whenever you cast an Elf spell, you may have this creature deal 2 damage to target creature with
//! flying.
// End of the generated card header.
// Provisional (unread 87768c8be411, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LysAlanaBowmaster
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Subtype(Subtype::Elf)))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
            )),
    ])
    .card();
