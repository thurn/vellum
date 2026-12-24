// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Tracer {1}{G}
//! Creature — Insect Druid, 2/1
//!
//! When this creature enters, you may put target card from a graveyard on the bottom of its owner's
//! library.
// End of the generated card header.
// Provisional (unread 19443b70aae1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoTracer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&may(
            you(),
            &put_into_library(target(), LibraryPosition::Bottom),
        ))])
    .card();
