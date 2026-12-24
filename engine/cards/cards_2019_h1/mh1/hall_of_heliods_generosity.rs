// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Heliod's Generosity
//! Legendary Land
//!
//! {T}: Add {C}.
//! {1}{W}, {T}: Put target enchantment card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (unread 1f7379061139, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallOfHeliodsGenerosity
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
