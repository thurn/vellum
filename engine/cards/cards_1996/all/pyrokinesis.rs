// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrokinesis {4}{R}{R}
//! Instant
//!
//! You may exile a red card from your hand rather than pay this spell's mana cost.
//! Pyrokinesis deals 4 damage divided as you choose among any number of target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyrokinesis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, 4))
        .effect(&deal_divided(4))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::RED),
        )],
    }])
    .card();
