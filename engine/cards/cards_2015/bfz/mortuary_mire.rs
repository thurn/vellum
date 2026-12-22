// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortuary Mire
//! Land
//!
//! This land enters tapped.
//! When this land enters, you may put target creature card from your graveyard on top of your
//! library.
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft 55f242aa600e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MortuaryMire
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(
                you(),
                &put_into_library(target(), LibraryPosition::Top),
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    ])
    .card();
