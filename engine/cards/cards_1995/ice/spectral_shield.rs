// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Shield {1}{W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2 and can't be the target of spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralShield
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    when: When::Never,
                    what: Governed::CantBeTargetedBySpells {
                        objects: Objects::AttachedTo,
                        spells: Filter::Any,
                    },
                }
            },
        )
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
