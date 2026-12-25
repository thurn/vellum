// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant Guard {X}{2}{G}
//! Creature — Tyranid, 3/3
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Shieldwall — Sacrifice this creature: Creatures you control with counters on them gain hexproof
//! and indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 6ef8327fdb2b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantGuard
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Shieldwall")])
    .card();
