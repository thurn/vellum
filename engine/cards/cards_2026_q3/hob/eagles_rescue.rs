// Generated from the card store by `just card header`: notes go below the end marker.
//! Eagle's Rescue {2}{W/U}{W/U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying.
//! {2}{W/U}{W/U}: Return this card from your graveyard to the battlefield attached to target
//! creature you control with power 1 or less. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EaglesRescue
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::mana(mana("{W/U}{W/U}{2}")))
            .as_a_sorcery()
            .in_graveyard()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(1),
                ]),
            ))
            .effect(&put_onto_attached(
                &onto_battlefield(this()),
                &Filter::OneOf(&target()),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
