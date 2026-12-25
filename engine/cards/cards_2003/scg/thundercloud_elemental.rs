// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundercloud Elemental {5}{U}{U}
//! Creature — Elemental, 3/4
//!
//! Flying
//! {3}{U}: Tap all creatures with toughness 2 or less.
//! {3}{U}: All other creatures lose flying until end of turn.
// End of the generated card header.
// Provisional (unread ebde6e367bba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundercloudElemental
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&Effect::Tap(permanents(
            Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(2)]),
        ))),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&modify(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
