// Generated from the card store by `just card header`: notes go below the end marker.
//! Augur of Skulls {1}{B}
//! Creature — Skeleton Wizard, 1/1
//!
//! {1}{B}: Regenerate this creature.
//! Sacrifice this creature: Target player discards two cards. Activate only during your upkeep.
// End of the generated card header.
// Provisional (unread 952805a7f6ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AugurOfSkulls
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
    ])
    .card();
