// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of the Dead {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature card in a graveyard
//! When this Aura enters, if it's on the battlefield, it loses "enchant creature card in a
//! graveyard" and gains "enchant creature put onto the battlefield with this Aura." Put enchanted
//! creature card onto the battlefield tapped under your control and attach this Aura to it. When
//! this Aura leaves the battlefield, that creature's controller sacrifices it.
//! Enchanted creature gets +1/+1 and doesn't untap during its controller's untap step.
//! At the beginning of the upkeep of enchanted creature's controller, that player may pay {1}{B}.
//! If the player does, untap that creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanceOfTheDead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
