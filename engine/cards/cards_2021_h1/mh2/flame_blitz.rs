// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Blitz {R}
//! Enchantment
//!
//! At the beginning of your end step, this enchantment deals 5 damage to each planeswalker.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft d1621e471222: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
