// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Ransom {2}{U}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! Discard two cards: This Aura's controller sacrifices it, then draws two cards. Only your
//! opponents may activate this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulRansom
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .effect(&sequence(&[
            // "This Aura's controller sacrifices it": not the opponent who activates this.
            sacrifice(Objects::Matching(&Objects::This, Filter::Any)),
            draw(controller_of(Objects::Those), 2),
        ]))
        .opponents_only(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
