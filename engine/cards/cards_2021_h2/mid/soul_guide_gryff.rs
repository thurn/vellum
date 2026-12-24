// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul-Guide Gryff {4}{W}
//! Creature — Hippogriff Spirit, 3/4
//!
//! Flying
//! When this creature enters, exile up to one target card from a graveyard.
// End of the generated card header.
// Provisional (unread 70c3c95f69f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulGuideGryff
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&exile(target()))])
    .card();
