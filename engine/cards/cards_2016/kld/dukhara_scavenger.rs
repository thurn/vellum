// Generated from the card store by `just card header`: notes go below the end marker.
//! Dukhara Scavenger {5}{B}
//! Creature — Crocodile, 4/6
//!
//! When this creature enters, you may put target artifact or creature card from your graveyard on
//! top of your library.
// End of the generated card header.
// Provisional (unread 6b2535c7130c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DukharaScavenger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&may(
            you(),
            &put_into_library(target(), LibraryPosition::Top),
        ))])
    .card();
