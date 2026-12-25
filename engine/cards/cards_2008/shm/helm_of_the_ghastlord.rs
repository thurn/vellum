// Generated from the card store by `just card header`: notes go below the end marker.
//! Helm of the Ghastlord {3}{U/B}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is blue, it gets +1/+1 and has "Whenever this creature deals
//! damage to an opponent, draw a card."
//! As long as enchanted creature is black, it gets +1/+1 and has "Whenever this creature deals
//! damage to an opponent, that player discards a card."
// End of the generated card header.
// Provisional (unread a3c71cbb7ae0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelmOfTheGhastlord
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLUE),
            )),
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLACK),
            )),
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(1)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
            .effect(&discard(that_player(), 1)),
    ])
    .card();
