// Generated from the card store by `just card header`: notes go below the end marker.
//! Moss-Pit Skeleton {B}{G}
//! Creature — Plant Skeleton, 2/2
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! If this creature was kicked, it enters with three +1/+1 counters on it.
//! Whenever one or more +1/+1 counters are put on a creature you control, if this card is in your
//! graveyard, you may put this card on top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS_PUT: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::A(creature_you_control()),
)
.batched();

pub static CARD: CardDef = Printed::MossPitSkeleton
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::triggered(&COUNTERS_PUT)
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&may(
                you(),
                &put_into_library(this_card_in_graveyard(), LibraryPosition::Top),
            )),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
