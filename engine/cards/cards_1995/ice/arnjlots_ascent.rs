// Generated from the card store by `just card header`: notes go below the end marker.
//! Arnjlot's Ascent {1}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {1}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread e2e909695a23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArnjlotsAscent
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{U}"))),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
