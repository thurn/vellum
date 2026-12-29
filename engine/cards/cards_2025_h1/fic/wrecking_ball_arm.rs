// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrecking Ball Arm {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has base power and toughness 7/7 and can't be blocked by creatures with power
//! 2 or less.
//! Equip legendary creature {3}
//! Equip {7}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Equip legendary creature": a legendary creature you control.
static LEGENDARY_CREATURE: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]))];

pub static CARD: CardDef = Printed::WreckingBallArm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(7),
                &Amount::Fixed(7),
            )],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::equip_quality(&LEGENDARY_CREATURE, mana("{3}")),
        Ability::equip(mana("{7}")),
    ])
    .card();

