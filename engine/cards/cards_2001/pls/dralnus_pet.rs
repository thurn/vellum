// Generated from the card store by `just card header`: notes go below the end marker.
//! Dralnu's Pet {1}{U}{U}
//! Creature — Shapeshifter, 2/2
//!
//! Kicker—{2}{B}, Discard a creature card. (You may pay {2}{B} and discard a creature card in
//! addition to any other costs as you cast this spell.)
//! If this creature was kicked, it enters with flying and with X +1/+1 counters on it, where X is
//! the discarded card's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DralnusPet
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[CostPart::discard(creature())],
    }])
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::ManaValue(Objects::Paid(CostAction::Discard)),
        Keywords::FLYING,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .card();
