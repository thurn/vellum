// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitu-Ghazi Inspector {1}{G}
//! Creature — Elf Detective, 1/3
//!
//! As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total
//! mana value 6 or greater from your graveyard.)
//! Reach
//! When this creature enters, if evidence was collected, put a +1/+1 counter on target creature and
//! you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VituGhaziInspector
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Evidence(6)])
    .abilities(&[when_enters(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 1),
        gain_life(you(), 2),
    ]))
    .only_if(&Condition::Paid(CastingKind::Evidence))
    .target(&TargetSpec::creature())])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
