// Generated from the card store by `just card header`: notes go below the end marker.
//! Omenpath Journey {3}{G}
//! Enchantment
//!
//! When this enchantment enters, search your library for up to five land cards that have different
//! names, exile them, then shuffle.
//! At the beginning of your end step, choose a card at random exiled with this enchantment and put
//! it onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::OmenpathJourney
    .abilities(&[
        when_enters(&Effect::Search {
            player: you(),
            filter: land(),
            count: Amount::Fixed(5),
            found: Found::DifferentNamesExileWithThis,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::ChooseAtRandom(Objects::ExiledWithThis),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield_under(those(), Players::You)
            }),
        ])),
    ])
    .card();
