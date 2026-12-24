// Generated from the card store by `just card header`: notes go below the end marker.
//! Injector Crocodile {4}{B}{B}
//! Creature — Phyrexian Crocodile, 5/5
//!
//! When this creature dies, incubate 3. (Create an Incubator token with three +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread b53b57cf42db, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InjectorCrocodile
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3)))),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Swamp)),
        ),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
