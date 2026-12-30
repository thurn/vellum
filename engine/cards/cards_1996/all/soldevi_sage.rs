// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Sage {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}, Sacrifice two lands: Draw three cards, then discard one of them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviSage
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Types(Types::LAND), 2),
    ]))
    .effect(&sequence(&[
        draw(you(), 3),
        choose_cards_among(you(), those(), 1),
        discard_cards(those()),
    ]))])
    .card();
