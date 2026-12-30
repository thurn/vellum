// Generated from the card store by `just card header`: notes go below the end marker.
//! Selvala's Enforcer {3}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Parley — When this creature enters, each player reveals the top card of their library. For each
//! nonland card revealed this way, put a +1/+1 counter on this creature. Then each player draws a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards revealed that are no lands, counted before the draws make each a new object (see
/// CR 400.7).
static NONLANDS: Objects = matching(&Objects::RevealedBy(&Players::EachPlayer), nonland());

pub static CARD: CardDef = Printed::SelvalasEnforcer
    .abilities(&[when_enters(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&NONLANDS),
        },
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card();
