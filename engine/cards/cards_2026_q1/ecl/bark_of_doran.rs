// Generated from the card store by `just card header`: notes go below the end marker.
//! Bark of Doran {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+1.
//! As long as equipped creature's toughness is greater than its power, it assigns combat damage
//! equal to its toughness rather than its power.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkOfDoran
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            Objects::AttachedTo,
            Assigns::Toughness,
        ))
        .only_if(&Condition::Is(
            Objects::AttachedTo,
            Filter::Stat {
                stat: Stat::Toughness,
                cmp: Comparison::MoreThan,
                value: StatValue::OwnPower,
            },
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
