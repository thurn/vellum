// Generated from the card store by `just card header`: notes go below the end marker.
//! Nine-Ringed Bo {3}
//! Artifact
//!
//! {T}: This artifact deals 1 damage to target Spirit creature. If that creature would die this
//! turn, exile it instead.
// End of the generated card header.
// Provisional (unread 797f50e83544, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NineRingedBo
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Spirit),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
