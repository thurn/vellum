// Generated from the card store by `just card header`: notes go below the end marker.
//! Stomp and Howl {2}{G}
//! Sorcery
//!
//! Destroy target artifact and target enchantment.
// End of the generated card header.
// Provisional (unread 3b759189bdff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StompAndHowl
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT)),
        ])
        .effect(&destroy(Objects::And(&target(), &nth_target(1))))])
    .card();
