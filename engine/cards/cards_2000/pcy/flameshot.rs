// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameshot {3}{R}
//! Sorcery
//!
//! You may discard a Mountain card rather than pay this spell's mana cost.
//! Flameshot deals 3 damage divided as you choose among one, two, or three target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flameshot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 3))
        .effect(&deal_divided(3))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::discard(Filter::Subtype(Subtype::Mountain))],
    )])
    .card();
