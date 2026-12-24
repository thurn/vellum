// Generated from the card store by `just card header`: notes go below the end marker.
//! Ridged Kusite {B}
//! Creature — Horror Spellshaper, 1/1
//!
//! {1}{B}, {T}, Discard a card: Target creature gets +1/+0 and gains first strike until end of
//! turn.
// End of the generated card header.
// Provisional (unread 39fcad85fca2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidgedKusite
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
