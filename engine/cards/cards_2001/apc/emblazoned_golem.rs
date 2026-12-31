// Generated from the card store by `just card header`: notes go below the end marker.
//! Emblazoned Golem {2}
//! Artifact Creature — Golem, 1/2
//!
//! Kicker {X} (You may pay an additional {X} as you cast this spell.)
//! Spend only colored mana on X. No more than one mana of each color may be spent this way.
//! If this creature was kicked, it enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmblazonedGolem
    .abilities(&[Ability::replacing(
        &const { Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::X) },
    )
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::X,
        min_x: 0,
        parts: &[CostPart::SPEND_ONE_OF_EACH_COLOR_ON_X],
    }])
    .card();
