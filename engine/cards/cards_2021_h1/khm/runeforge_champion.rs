// Generated from the card store by `just card header`: notes go below the end marker.
//! Runeforge Champion {2}{W}
//! Creature — Dwarf Warrior, 2/3
//!
//! When this creature enters, you may search your library and/or graveyard for a Rune card, reveal
//! it, and put it into your hand. If you search your library this way, shuffle.
//! You may pay {1} rather than pay the mana cost for Rune spells you cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneforgeChampion
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Subtype(Subtype::Rune),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        )),
        Ability::rule_change(&RuleChange::pay_instead(
            Players::You,
            Filter::Subtype(Subtype::Rune),
            mana("{1}"),
        )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::And, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
