// Generated from the card store by `just card header`: notes go below the end marker.
//! Cliffside Rescuer {1}{W}
//! Creature — Kor Soldier, 2/2
//!
//! Vigilance
//! {T}, Sacrifice this creature: Target permanent you control gains protection from each of your
//! opponents until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything controlled by those players.)
// End of the generated card header.
// Provisional (unread af3395424b29, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CliffsideRescuer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Whose(&Players::You),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddProtection(Protection::YOUR_OPPONENTS)],
            Duration::EndOfTurn,
        ))])
    .card();
