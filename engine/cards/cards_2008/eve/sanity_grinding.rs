// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanity Grinding {U}{U}{U}
//! Sorcery
//!
//! Chroma — Reveal the top ten cards of your library. For each blue mana symbol in the mana costs
//! of the revealed cards, target opponent mills a card. Then put the cards you revealed this way on
//! the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The ten cards revealed.
const THEM: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::SanityGrinding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(top_of_library(&Players::You, 10)),
            Effect::Mill {
                player: target_player(),
                count: Amount::ManaSymbols {
                    objects: THEM,
                    colors: Colors::BLUE,
                },
            },
            put_into_library(THEM, LibraryPosition::BottomAnyOrder),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
