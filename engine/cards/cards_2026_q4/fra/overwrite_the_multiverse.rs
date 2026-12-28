// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwrite the Multiverse {4}{B}{B}
//! Sorcery
//!
//! Exile all creatures. Empower Jace X, where X is the number of creatures exiled this way. (Put
//! that many loyalty counters on a Jace token you control. If you don't control one, first create a
//! blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwriteTheMultiverse
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Types(Types::CREATURE))),
        Effect::Keyword(&KeywordEffect::EmpowerJace(Amount::ThatMany)),
    ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
