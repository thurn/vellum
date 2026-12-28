// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophesied End {1}{W}
//! Instant
//!
//! Destroy target creature. If it wasn't attacking, its controller draws a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProphesiedEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Attacking),
            &destroy(target()),
            &sequence(&[destroy(target()), draw(its_controller(), 1)]),
        ))])
    .card();
