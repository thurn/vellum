// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyreaping {1}{G}
//! Sorcery
//!
//! Skyreaping deals damage to each creature with flying equal to your devotion to green. (Each {G}
//! in the mana costs of permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Provisional (unread 2bb32504d0cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skyreaping
    .abilities(&[Ability::spell()
        .recipient_first()
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::Devotion {
                players: Players::You,
                colors: Colors::GREEN,
            },
        })])
    .card();
