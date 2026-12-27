// Generated from the card store by `just card header`: notes go below the end marker.
//! Pore Over the Pages {3}{U}{U}
//! Sorcery
//!
//! Draw three cards, untap up to two lands, then discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoreOverThePages
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        untap_up_to(you(), 2, permanents(Filter::Types(Types::LAND))),
        discard(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
