// Generated from the card store by `just card header`: notes go below the end marker.
//! Implement of Combustion {1}
//! Artifact
//!
//! {R}, Sacrifice this artifact: It deals 1 damage to target player or planeswalker.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread d09351714779, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementOfCombustion
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
