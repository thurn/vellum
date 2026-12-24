// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocksteady, Crash Courser {4}{G}{G}
//! Legendary Creature — Rhino Mutant, 7/7
//!
//! Rocksteady can't be blocked by more than one creature.
//! Boars you control can't be blocked by more than one creature.
//! Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 95076bd1fd2c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RocksteadyCrashCourser
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::rule_change(&blocked_by(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Boar),
            ])),
            BlockedBy::AtMost(1),
        )),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Forest)),
        ),
    ])
    .card();
