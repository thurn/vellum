// Generated from the card store by `just card header`: notes go below the end marker.
//! Moira, Urborg Haunt {2}{B}
//! Legendary Creature — Spirit Wizard, 3/2
//!
//! Menace
//! Whenever Moira deals combat damage to a player, return to the battlefield target creature card
//! in your graveyard that was put there from the battlefield this turn.
// End of the generated card header.
// Provisional (unread 9815dfeceb93, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoiraUrborgHaunt
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
