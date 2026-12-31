// Generated from the card store by `just card header`: notes go below the end marker.
//! Spatial Binding {U}{B}
//! Enchantment
//!
//! Pay 1 life: Until your next upkeep, target permanent can't phase out.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpatialBinding
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)]))
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::CantPhaseOut(target()),
                    when: When::Never,
                },
                duration: Duration::UntilYourNextUpkeep,
            }),
    ])
    .card();
