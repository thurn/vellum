// Generated from the card store by `just card header`: notes go below the end marker.
//! Baldur's Gate
//! Legendary Land — Gate
//!
//! {T}: Add {C}.
//! {2}, {T}: Add X mana of any one color, where X is the number of other Gates you control.
// End of the generated card header.
// Provisional (unread 1aea0551aad6, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaldursGate
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            &[Term::counted_of_one_color(Amount::Count(&Objects::Other(
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                ])),
            )))],
        )
        .where_x(),
    ])
    .card();
