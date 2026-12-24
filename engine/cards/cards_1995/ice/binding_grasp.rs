// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding Grasp {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, sacrifice this Aura unless you pay {1}{U}.
//! You control enchanted creature.
//! Enchanted creature gets +0/+1.
// End of the generated card header.
// Phase draft c1533921b00d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::BindingGrasp
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}{U}"))),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::Control],
            }),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(0, 1)],
            }),
        ])
        .card();
