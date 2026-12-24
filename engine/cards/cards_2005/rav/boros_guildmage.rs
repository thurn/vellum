// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Guildmage {R/W}{R/W}
//! Creature — Human Wizard, 2/2
//!
//! {1}{R}: Target creature gains haste until end of turn.
//! {1}{W}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 613b3f7c3d92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
