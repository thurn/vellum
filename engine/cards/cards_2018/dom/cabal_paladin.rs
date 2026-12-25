// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Paladin {3}{B}
//! Creature — Human Knight, 4/2
//!
//! Whenever you cast a historic spell, this creature deals 2 damage to each opponent. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 402fb4627e2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalPaladin
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
