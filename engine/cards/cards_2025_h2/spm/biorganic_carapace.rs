// Generated from the card store by `just card header`: notes go below the end marker.
//! Biorganic Carapace {2}{W}{U}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+2 and has "Whenever this creature deals combat damage to a player,
//! draw a card for each modified creature you control." (Equipment, Auras you control, and counters
//! are modifications.)
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
static MODIFIED_CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Modified,
    Filter::Whose(&Players::You),
]));
pub static CARD: CardDef = Printed::BiorganicCarapace
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: Players::You,
            count: Amount::Count(&MODIFIED_CREATURES_YOU_CONTROL),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
