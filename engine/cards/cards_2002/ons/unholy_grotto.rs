// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Grotto
//! Land
//!
//! {T}: Add {C}.
//! {B}, {T}: Put target Zombie card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (unread a19fac852bf2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnholyGrotto
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
