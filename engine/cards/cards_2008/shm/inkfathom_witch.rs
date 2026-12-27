// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkfathom Witch {1}{U/B}
//! Creature — Merfolk Wizard, 1/1
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! {2}{U}{B}: Each unblocked creature has base power and toughness 4/1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InkfathomWitch
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}{B}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Unblocked,
            ])),
            &[Modification::SetBasePt(
                &Amount::Fixed(4),
                &Amount::Fixed(1),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
