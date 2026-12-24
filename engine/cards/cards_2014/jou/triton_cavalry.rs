// Generated from the card store by `just card header`: notes go below the end marker.
//! Triton Cavalry {3}{U}
//! Creature — Merfolk Soldier, 2/4
//!
//! Heroic — Whenever you cast a spell that targets this creature, you may return target enchantment
//! to its owner's hand.
// End of the generated card header.
// Provisional (unread fc425ca2c6ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TritonCavalry
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
