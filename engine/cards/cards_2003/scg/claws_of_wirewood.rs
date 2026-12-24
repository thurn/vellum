// Generated from the card store by `just card header`: notes go below the end marker.
//! Claws of Wirewood {3}{G}
//! Sorcery
//!
//! Claws of Wirewood deals 3 damage to each creature with flying and each player.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 0f88d272fb04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClawsOfWirewood
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ),
            amount: Amount::Fixed(3),
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
