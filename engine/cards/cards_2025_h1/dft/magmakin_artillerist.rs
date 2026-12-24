// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmakin Artillerist {2}{R}
//! Creature — Elemental Pirate, 1/4
//!
//! Whenever you discard one or more cards, this creature deals that much damage to each opponent.
//! Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
//! When you cycle this card, it deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmakinArtillerist
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Carried,
            },
        ),
        Ability::cycling(mana("{1}{R}")),
        Ability::when_cycled(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
