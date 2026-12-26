// Generated from the card store by `just card header`: notes go below the end marker.
//! Ronin Cliffrider {3}{R}{R}
//! Creature — Human Samurai, 2/2
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! Whenever this creature attacks, you may have it deal 1 damage to each creature defending player
//! controls.
// End of the generated card header.
// Provisional (unread dc5933c9f89e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoninCliffrider
    .abilities(&[
        Ability::bushido(1),
        whenever_attacks(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
                amount: Amount::Fixed(1),
            },
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
