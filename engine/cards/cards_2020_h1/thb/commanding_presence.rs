// Generated from the card store by `just card header`: notes go below the end marker.
//! Commanding Presence {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has first strike and "Whenever this creature deals combat
//! damage to a player, create a 1/1 white Human Soldier creature token."
// End of the generated card header.
// Provisional (unread eeae6da9d90a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Commanding Presence
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::CommandingPresence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &HUMAN_SOLDIER,
            1,
        )),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
