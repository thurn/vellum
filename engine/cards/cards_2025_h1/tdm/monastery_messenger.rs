// Generated from the card store by `just card header`: notes go below the end marker.
//! Monastery Messenger {2/U}{2/R}{2/W}
//! Creature — Bird Scout, 2/3
//!
//! Flying, vigilance
//! When this creature enters, put up to one target noncreature, nonland card from your graveyard on
//! top of your library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonasteryMessenger
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
