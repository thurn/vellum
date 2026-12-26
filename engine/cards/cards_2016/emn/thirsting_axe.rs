// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirsting Axe {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+0.
//! At the beginning of your end step, if equipped creature didn't deal combat damage to a creature
//! this turn, sacrifice it.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// An Equipment attached to no creature has no "equipped creature" to have dealt nothing.
static DEALT_NO_CREATURE_DAMAGE: Condition = Condition::All(&[
    Condition::Is(Objects::AttachedTo, creature()),
    Condition::Not(&Condition::DealtCombatDamageToCreatureThisTurn(
        Objects::AttachedTo,
    )),
]);

pub static CARD: CardDef = Printed::ThirstingAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&DEALT_NO_CREATURE_DAMAGE)
            .effect(&sacrifice(Objects::AttachedTo)),
        Ability::equip(mana("{2}")),
    ])
    .card();
