// Generated from the card store by `just card header`: notes go below the end marker.
//! Darwin, Adaptive Mutant {1}{G}
//! Legendary Creature — Mutant Hero, 2/1
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Remove two +1/+1 counters from Darwin: He gains indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy him.)
// End of the generated card header.
// Provisional (unread 6e3ed810b0f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarwinAdaptiveMutant
    .abilities(&[
        Ability::evolve(),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::PlusOne,
            2,
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
