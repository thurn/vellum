// Generated from the card store by `just card header`: notes go below the end marker.
//! Total War {3}{R}
//! Enchantment
//!
//! Whenever a player attacks with one or more creatures, destroy all untapped non-Wall creatures
//! that player controls that didn't attack, except for creatures the player hasn't controlled
//! continuously since the beginning of the turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TotalWar
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::EachPlayer)).effect(&destroy(
            permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Wall)),
                    Filter::Not(&Filter::Tapped),
                    Filter::Not(&Filter::AttackedThisCombat),
                    Filter::Not(&Filter::CameUnderControlThisTurn),
                ]),
            ),
        )),
    ])
    .card();
