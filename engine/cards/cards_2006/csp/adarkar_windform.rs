// Generated from the card store by `just card header`: notes go below the end marker.
//! Adarkar Windform {4}{U}
//! Snow Creature — Illusion, 3/3
//!
//! Flying
//! {1}{S}: Target creature loses flying until end of turn. ({S} can be paid with one mana from a
//! snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdarkarWindform
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{S}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
