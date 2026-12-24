// Generated from the card store by `just card header`: notes go below the end marker.
//! Triceraton Regenta {2}{W}
//! Creature — Dinosaur Noble, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Whenever this creature attacks, untap up to one other target creature.
// End of the generated card header.
// Provisional (unread 0bb8634afb9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriceratonRegenta
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&Effect::Untap(target()))])
    .card();
