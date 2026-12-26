// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Quarry
//! Land
//!
//! {T}: Add {C}.
//! {5}, {T}: Add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (unread 9e50e1fd79ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalQuarry
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{5}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
        ),
    ])
    .card();
