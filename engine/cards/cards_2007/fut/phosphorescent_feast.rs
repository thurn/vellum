// Generated from the card store by `just card header`: notes go below the end marker.
//! Phosphorescent Feast {2}{G}{G}{G}
//! Sorcery
//!
//! Chroma — Reveal any number of cards in your hand. You gain 2 life for each green mana symbol in
//! those cards' mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhosphorescentFeast
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            cards_in(Zone::Hand, &Players::You, Filter::Any),
            Prompt::new(Purpose::Choose),
        ),
        reveal(those()),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::ManaSymbols {
                    objects: Objects::Those,
                    colors: Colors::GREEN,
                },
            ),
        },
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
