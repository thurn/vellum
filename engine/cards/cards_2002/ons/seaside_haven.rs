// Generated from the card store by `just card header`: notes go below the end marker.
//! Seaside Haven
//! Land
//!
//! {T}: Add {C}.
//! {W}{U}, {T}, Sacrifice a Bird: Draw a card.
// End of the generated card header.
// Provisional (unread ad1d56d9df5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasideHaven
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{W}{U}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Bird)),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
