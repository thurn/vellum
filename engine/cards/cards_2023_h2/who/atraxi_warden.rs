// Generated from the card store by `just card header`: notes go below the end marker.
//! Atraxi Warden {4}{W}{W}
//! Creature — Alien Eye, 6/6
//!
//! Flying
//! When this creature enters, exile up to one target tapped creature.
//! Suspend 5—{1}{W} (Rather than cast this card from your hand, you may pay {1}{W} and exile it
//! with five time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread 24601efe8e5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtraxiWarden
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&exile(target())),
        Ability::suspend(5, mana("{1}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
