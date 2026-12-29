// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Vigor {4}{G}
//! Enchantment
//!
//! If one or more tokens would be created, twice that many of those tokens are created instead.
//! If one or more +1/+1 counters would be put on a creature, twice that many +1/+1 counters are put
//! on that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalVigor
    .abilities(&[
        Ability::replacing(&Replacement::tokens_created(
            Players::EachPlayer,
            Rewrite::Multiply(2),
        )),
        Ability::replacing(&Replacement::counters_put(
            &Filter::Types(Types::CREATURE),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Multiply(2),
        )),
    ])
    .card();
