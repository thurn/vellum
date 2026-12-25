// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Armont, the Redeemer {3}{G}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! When Syr Armont enters, create a Monster Role token attached to another target creature you
//! control. (If you control another Role on it, put that one into the graveyard. Enchanted creature
//! gets +1/+1 and has trample.)
//! Enchanted creatures you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, create_role};

pub static CARD: CardDef = Printed::SyrArmontTheRedeemer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, creature_you_control()).other())
            .effect(&Effect::Keyword(&create_role(&MONSTER_ROLE, target()))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Enchanted { ours: false },
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&MONSTER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
