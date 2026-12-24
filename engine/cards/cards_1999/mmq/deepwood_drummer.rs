// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Drummer {1}{G}
//! Creature — Human Spellshaper, 1/1
//!
//! {G}, {T}, Discard a card: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 84d778e117f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodDrummer
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
