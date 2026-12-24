// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Ruins
//! Legendary Land
//!
//! {T}: Add {C}.
//! {1}{U}, {T}: Put target artifact card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (unread 84e981f86efa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyRuins
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
