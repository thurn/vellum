// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of the Vault {B}
//! Creature — Human Cleric, 1/1
//!
//! Whenever an artifact is put into a graveyard from the battlefield, you may have target opponent
//! lose 1 life.
// End of the generated card header.
// Phase draft a026e7c33cfc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
