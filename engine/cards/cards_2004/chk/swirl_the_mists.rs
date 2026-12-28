// Generated from the card store by `just card header`: notes go below the end marker.
//! Swirl the Mists {2}{U}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a color word.
//! All instances of color words in the text of spells and permanents are changed to the chosen
//! color word.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwirlTheMists
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Any),
            condition: None,
            modifications: &[Modification::ReadColorWordsAsChosen],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWIRL: &str = Card::SwirlTheMists;
    const MOON: &str = Card::BadMoon;
    const LIONS: &str = Card::SavannahLions;
    const KNIGHT: &str = Card::BlackKnight;

    pub const SCENARIOS: &[Scenario] = &[
        // Bad Moon's "black creatures" are white ones from then on. How a card in a hand reads as
        // it is cast is in the tests of text changes in `vellum_cards`, since Forge reads the
        // printed word there.
        Scenario::new("a permanent already there reads the chosen color word")
            .interaction(&[MOON, LIONS, KNIGHT])
            .battlefield(
                P0,
                &[
                    MOON,
                    LIONS,
                    KNIGHT,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[SWIRL, Card::Island])
            .actions(&[
                ME.pt(LIONS, 2, 1),
                ME.pt(KNIGHT, 3, 3),
                ME.casts(SWIRL),
                Resolve,
                ME.chooses_color(Colors::WHITE),
                ME.pt(LIONS, 3, 2),
                ME.pt(KNIGHT, 2, 2),
            ]),
    ];
}
