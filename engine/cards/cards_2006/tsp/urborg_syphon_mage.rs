// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Syphon-Mage {2}{B}
//! Creature — Human Spellshaper, 2/2
//!
//! {2}{B}, {T}, Discard a card: Each other player loses 2 life. You gain life equal to the life
//! lost this way.
// End of the generated card header.
// Provisional (unread 8f968f3e0b33, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgSyphonMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&sequence(&[
        lose_life(Players::EachOther(&Players::You), 2),
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
