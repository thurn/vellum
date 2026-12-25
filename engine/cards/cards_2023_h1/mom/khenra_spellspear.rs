// Generated from the card store by `just card header`: notes go below the end marker.
//! Khenra Spellspear {1}{R}
//! Creature — Jackal Warrior, 2/2
//!
//! Trample
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {3}{U/P}: Transform this creature. Activate only as a sorcery. ({U/P} can be paid with either
//! {U} or 2 life.)
//!
//! Gitaxian Spellstalker
//! Creature — Phyrexian Jackal, 3/3
//!
//! Trample, ward {2}, prowess, prowess (Each instance of prowess triggers separately.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KhenraSpellspear,
    PrintedShape::KhenraSpellspear,
    &[
        Printed::KhenraSpellspear
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::prowess(),
                Ability::activated(Cost::mana(mana("{U/P}{3}")))
                    .as_a_sorcery()
                    .effect(&transform(this())),
            ]),
        Printed::GitaxianSpellstalker
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::ward(Cost::mana(mana("{2}"))),
                Ability::prowess(),
                Ability::prowess(),
            ]),
    ],
);
