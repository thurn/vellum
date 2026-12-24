// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Lore {2}{B}
//! Enchantment
//!
//! When this enchantment enters, draw three cards.
//! At the beginning of your end step, you lose 2 life for each card in your hand.
// End of the generated card header.
// Provisional (unread c73661a190cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicLore
    .abilities(&[
        when_enters(&draw(you(), 3)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::LoseLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            ),
        }),
    ])
    .card();
