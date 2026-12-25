// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic of Sauron {4}
//! Artifact
//!
//! {T}: Add two mana in any combination of {U}, {B}, and/or {R}.
//! {3}, {T}: Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread c60a9f1729ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicOfSauron
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::each_of(
                (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index()),
                2,
            )],
        ),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
