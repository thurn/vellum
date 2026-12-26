// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodwater Entity {1}{U}{R}
//! Creature — Elemental, 2/2
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, you may put target instant or sorcery card from your graveyard on top
//! of your library.
// End of the generated card header.
// Provisional (unread 4fb5b2857c6c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodwaterEntity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&may(
                you(),
                &put_into_library(target(), LibraryPosition::Top),
            )),
    ])
    .card();
