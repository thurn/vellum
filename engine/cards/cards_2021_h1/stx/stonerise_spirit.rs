// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonerise Spirit {1}{W}
//! Creature — Spirit Bird, 1/2
//!
//! Flying
//! {4}, Exile a card from your graveyard: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread cfe0b3eb9717, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneriseSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[CostPart::exile(1, Zone::Graveyard, Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
