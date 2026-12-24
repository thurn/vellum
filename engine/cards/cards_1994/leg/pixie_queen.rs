// Generated from the card store by `just card header`: notes go below the end marker.
//! Pixie Queen {2}{G}{G}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {G}{G}{G}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread dec5a2e45f36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PixieQueen
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
