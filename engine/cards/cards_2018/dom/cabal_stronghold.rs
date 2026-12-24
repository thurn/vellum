// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Stronghold
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}: Add {B} for each basic Swamp you control.
// End of the generated card header.
// Provisional (unread 3fff249b487b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalStronghold
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{3}"), &[CostPart::TAP]),
            &[Term::counted(
                ManaColor::Black,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::BASIC),
                ]))),
            )],
        ),
    ])
    .card();
