// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Guildmage {R/W}{R/W}
//! Creature — Human Wizard, 2/2
//!
//! {1}{R}: Target creature gains haste until end of turn.
//! {1}{W}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 613b3f7c3d92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
