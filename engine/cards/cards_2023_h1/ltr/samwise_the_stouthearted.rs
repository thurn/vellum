// Generated from the card store by `just card header`: notes go below the end marker.
//! Samwise the Stouthearted {1}{W}
//! Legendary Creature — Halfling Peasant, 2/1
//!
//! Flash
//! When Samwise enters, choose up to one target permanent card in your graveyard that was put there
//! from the battlefield this turn. Return it to your hand. Then the Ring tempts you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamwiseTheStouthearted
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                yours(),
                Filter::PutIntoGraveyardThisTurn {
                    from: Some(Zone::Battlefield),
                },
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), ring_tempts(you())]))])
    .card()
    .creating(&crate::designations::RING_LEVELS);
