// Generated from the card store by `just card header`: notes go below the end marker.
//! Sailmonger {3}{U}
//! Creature — Human Monger, 3/3
//!
//! {2}: Target creature gains flying until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sailmonger
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
