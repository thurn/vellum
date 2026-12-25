// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloombrute {2}{G}{W}
//! Creature — Plant Elemental, 4/4
//!
//! Whenever you gain life, draw a card. This ability triggers only once each turn.
//! {4}{G}{W}: Target creature gains trample and lifelink until end of turn.
// End of the generated card header.
// Provisional (unread fccf1f03cfd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bloombrute
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{4}{G}{W}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
