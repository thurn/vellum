// Generated from the card store by `just card header`: notes go below the end marker.
//! Manhole Cover {2}
//! Artifact
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this artifact enters, target creature gains indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy it.)
//! {2}, Sacrifice this artifact: Target player draws a card.
// End of the generated card header.
// Phase draft 49e7c9513656: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManholeCover
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
    ])
    .card();
