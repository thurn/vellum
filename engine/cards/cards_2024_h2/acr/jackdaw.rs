// Generated from the card store by `just card header`: notes go below the end marker.
//! Jackdaw {1}{U}{R}
//! Legendary Artifact — Vehicle, 4/4
//!
//! Whenever Jackdaw deals combat damage to a player, you may discard your hand. If you do, draw a
//! card for each artifact you control.
//! Crew 3
// End of the generated card header.
// Provisional (unread c53ed6ad09a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jackdaw
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(
                you(),
                &Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ),
            if_then(
                Condition::Did,
                &Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ),
        ])),
        Ability::crew(3),
    ])
    .card();
