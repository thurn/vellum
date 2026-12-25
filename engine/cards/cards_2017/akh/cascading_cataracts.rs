// Generated from the card store by `just card header`: notes go below the end marker.
//! Cascading Cataracts
//! Land
//!
//! Indestructible
//! {T}: Add {C}.
//! {5}, {T}: Add five mana in any combination of colors.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CascadingCataracts
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{5}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                5,
            )],
        ),
    ])
    .card();
