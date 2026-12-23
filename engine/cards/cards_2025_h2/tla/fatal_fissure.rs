// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Fissure {1}{B}
//! Instant
//!
//! Choose target creature. When that creature dies this turn, you earthbend 4. (Target land you
//! control becomes a 0/0 creature with haste that's still a land. Put four +1/+1 counters on it.
//! When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalFissure
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .target(&earthbend_target())
        .effect(&earthbend(target(), Amount::Fixed(4))),
    ])
    .card();
