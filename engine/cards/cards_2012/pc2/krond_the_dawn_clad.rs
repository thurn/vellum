// Generated from the card store by `just card header`: notes go below the end marker.
//! Krond the Dawn-Clad {G}{G}{G}{W}{W}{W}
//! Legendary Creature — Archon, 6/6
//!
//! Flying, vigilance
//! Whenever Krond attacks, if it's enchanted, exile target permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrondTheDawnClad
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Is(this(), Filter::Enchanted { ours: false }))
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&Effect::Exile(target()))])
    .card();
