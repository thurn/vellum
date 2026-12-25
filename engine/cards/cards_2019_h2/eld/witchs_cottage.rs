// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Cottage
//! Land — Swamp
//!
//! ({T}: Add {B}.)
//! This land enters tapped unless you control three or more other Swamps.
//! When this land enters untapped, you may put target creature card from your graveyard on top of
//! your library.
// End of the generated card header.
// Provisional (unread 324b8745843f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchsCottage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            3,
            &Filter::Subtype(Subtype::Swamp),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(
                you(),
                &put_into_library(target(), LibraryPosition::Top),
            )),
    ])
    .card();
