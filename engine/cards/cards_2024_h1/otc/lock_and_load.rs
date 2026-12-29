// Generated from the card store by `just card header`: notes go below the end marker.
//! Lock and Load {2}{U}
//! Sorcery
//!
//! Draw a card, then draw a card for each other instant and sorcery spell you've cast this turn.
//! Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LockAndLoad
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 1),
            Effect::Draw {
                player: you(),
                count: Amount::Difference(
                    &Amount::Tally(
                        Players::You,
                        Tally::SpellsCastMatching(&instant_or_sorcery()),
                        Span::ThisTurn,
                    ),
                    &Amount::Fixed(1),
                ),
            },
        ])),
        Ability::plot(mana("{3}{U}")),
    ])
    .card();
