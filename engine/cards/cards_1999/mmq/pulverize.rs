// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulverize {4}{R}{R}
//! Sorcery
//!
//! You may sacrifice two Mountains rather than pay this spell's mana cost.
//! Destroy all artifacts.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pulverize
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ARTIFACT))))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2)],
    )])
    .card();
