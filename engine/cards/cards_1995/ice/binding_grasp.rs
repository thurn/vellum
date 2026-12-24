// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding Grasp {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, sacrifice this Aura unless you pay {1}{U}.
//! You control enchanted creature.
//! Enchanted creature gets +0/+1.
// End of the generated card header.
// Provisional (unread c1533921b00d, rulings, ui): `just set debt` says what is left to settle.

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
