// Generated from the card store by `just card header`: notes go below the end marker.
//! Karumonix, the Rat King {1}{B}{B}
//! Legendary Creature — Phyrexian Rat, 3/3
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! Other Rats you control have toxic 1.
//! When Karumonix enters, look at the top five cards of your library. You may reveal any number of
//! Rat cards from among them and put the revealed cards into your hand. Put the rest on the bottom
//! of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarumonixTheRatKing
    .abilities(&[
        Ability::toxic(1),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Rat),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        when_enters(&dig_choose(
            you(),
            5,
            &Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::Subtype(Subtype::Rat),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Stop, Join::And, Join::Stop])])
    .grants(&[Ability::toxic(1)])
    .card();
