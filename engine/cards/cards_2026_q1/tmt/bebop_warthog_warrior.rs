// Generated from the card store by `just card header`: notes go below the end marker.
//! Bebop, Warthog Warrior {4}{B}
//! Legendary Creature — Boar Mutant Warrior, 5/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Rhinos you control have menace.
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread e2de224d2e3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BebopWarthogWarrior
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Rhino),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .card();
