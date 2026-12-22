// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Guardian {3}{W}{U}
//! Creature — Cat Soldier, 2/5
//!
//! {1}{W}{W}: Target creature you control gains protection from the color of your choice until end
//! of turn.
//! {1}{U}{U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Phase draft 0fda66229040: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredGuardian
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}{U}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
