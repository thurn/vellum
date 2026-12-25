// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Sacrifice {1}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature with mana value X.
//! Nahiri's Sacrifice deals X damage divided as you choose among any number of target creatures.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NahirisSacrifice
    .additional_cost(&[CostPart::sacrifice(Filter::All(&[
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        mana_value_is_x(),
    ]))])
    .abilities(&[Ability::spell()
        .x_from_cost()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&deal_x_divided())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
