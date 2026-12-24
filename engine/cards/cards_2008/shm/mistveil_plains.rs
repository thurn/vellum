// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistveil Plains
//! Land — Plains
//!
//! ({T}: Add {W}.)
//! This land enters tapped.
//! {W}, {T}: Put target card from your graveyard on the bottom of your library. Activate only if
//! you control two or more white permanents.
// End of the generated card header.
// Provisional (unread 76af69f23923, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistveilPlains
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::WHITE),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
