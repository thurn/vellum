// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Research {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature deals combat damage to a player, draw a card."
//! As long as enchanted creature is legendary, it gets +1/+1 and has ward {1}. (Whenever enchanted
//! creature becomes the target of a spell or ability an opponent controls, counter it unless that
//! player pays {1}.)
// End of the generated card header.
// Provisional (unread 670720fbce83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombatResearch
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Supertypes(Supertypes::LEGENDARY),
            )),
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(1)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
        Ability::ward(Cost::mana(mana("{1}"))),
    ])
    .card();
