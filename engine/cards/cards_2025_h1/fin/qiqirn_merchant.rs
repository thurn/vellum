// Generated from the card store by `just card header`: notes go below the end marker.
//! Qiqirn Merchant {2}{U}
//! Creature — Beast Citizen, 1/4
//!
//! {1}, {T}: Draw a card, then discard a card.
//! {7}, {T}, Sacrifice this creature: Draw three cards. This ability costs {1} less to activate for
//! each Town you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QiqirnMerchant
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 3))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Town),
                yours(),
            ])))),
    ])
    .card();
