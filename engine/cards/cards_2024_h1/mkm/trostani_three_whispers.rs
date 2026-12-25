// Generated from the card store by `just card header`: notes go below the end marker.
//! Trostani, Three Whispers {G}{G/W}{W}
//! Legendary Creature — Dryad, 4/4
//!
//! {1}{G}: Target creature gains deathtouch until end of turn.
//! {G/W}: Target creature gains vigilance until end of turn.
//! {2}{W}: Target creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 9e2b5d8e1539, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrostaniThreeWhispers
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{G/W}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
