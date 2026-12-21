// Generated from the card store by `just card header`: notes go below the end marker.
//! Indigo Faerie {1}{U}
//! Creature — Faerie Wizard, 1/1
//!
//! Flying
//! {U}: Target permanent becomes blue in addition to its other colors until end of turn.
// End of the generated card header.
// Phase draft 4da9a441b6f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndigoFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::AddColors(Colors::BLUE)],
            Duration::EndOfTurn,
        ))])
    .card();
