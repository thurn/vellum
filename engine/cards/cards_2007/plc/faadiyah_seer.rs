// Generated from the card store by `just card header`: notes go below the end marker.
//! Fa'adiyah Seer {1}{G}
//! Creature — Human Shaman, 1/1
//!
//! {T}: Draw a card and reveal it. If it isn't a land card, discard it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaadiyahSeer
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        draw(you(), 1),
        reveal(those()),
        if_then(
            Condition::Not(&Condition::CardIs(those(), land())),
            &discard_cards(those()),
        ),
    ]))])
    .card();
