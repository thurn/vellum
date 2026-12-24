// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of the Vault {B}
//! Creature — Human Cleric, 1/1
//!
//! Whenever an artifact is put into a graveyard from the battlefield, you may have target opponent
//! lose 1 life.
// End of the generated card header.
// Provisional (unread a026e7c33cfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfTheVault
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .target(&TargetSpec::opponent())
    .effect(&may(you(), &lose_life(target_player(), 1)))])
    .card();
