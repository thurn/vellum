// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarred Vinebreeder {1}{B}
//! Creature — Elf Shaman, 1/1
//!
//! {2}{B}, Exile an Elf card from your graveyard: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread b9a7969aaf62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarredVinebreeder
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Subtype(Subtype::Elf),
        )],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
