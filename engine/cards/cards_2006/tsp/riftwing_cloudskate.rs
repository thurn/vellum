// Generated from the card store by `just card header`: notes go below the end marker.
//! Riftwing Cloudskate {3}{U}{U}
//! Creature — Illusion, 2/2
//!
//! Flying
//! When this creature enters, return target permanent to its owner's hand.
//! Suspend 3—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread 3d15ed68a5aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiftwingCloudskate
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
        Ability::suspend(3, mana("{1}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
