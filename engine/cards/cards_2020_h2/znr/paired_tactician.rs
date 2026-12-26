// Generated from the card store by `just card header`: notes go below the end marker.
//! Paired Tactician {2}{W}
//! Creature — Human Warrior, 3/2
//!
//! Whenever this creature and at least one other Warrior attack, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PairedTactician
    .abilities(&[Ability::triggered(&Trigger::attacks_with_other(
        vellum_card::Subject::This,
        &Filter::Subtype(Subtype::Warrior),
        Players::You,
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
