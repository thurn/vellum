// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Blitz {R}
//! Enchantment
//!
//! At the beginning of your end step, this enchantment deals 5 damage to each planeswalker.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread d1621e471222, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameBlitz
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::PLANESWALKER))),
                amount: Amount::Fixed(5),
            },
        ),
        Ability::cycling(mana("{2}")),
    ])
    .card();
