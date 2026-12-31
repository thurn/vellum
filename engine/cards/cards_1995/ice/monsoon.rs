// Generated from the card store by `just card header`: notes go below the end marker.
//! Monsoon {2}{R}{G}
//! Enchantment
//!
//! At the beginning of each player's end step, tap all untapped Islands that player controls and
//! this enchantment deals X damage to the player, where X is the number of Islands tapped this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNTAPPED_ISLANDS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Island),
    Filter::Not(&Filter::Tapped),
]);

pub static CARD: CardDef = Printed::Monsoon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                Effect::Tap(permanents_controlled_by(
                    &Players::ThatPlayer,
                    UNTAPPED_ISLANDS,
                )),
                Effect::DealDamage {
                    to: Recipients::Players(that_player()),
                    amount: Amount::Count(&Objects::Tapped),
                },
            ],
        )),
    ])
    .card();
