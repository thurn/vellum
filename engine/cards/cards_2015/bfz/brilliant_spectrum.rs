// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Spectrum {3}{U}
//! Sorcery
//!
//! Converge — Draw X cards, where X is the number of colors of mana spent to cast this spell. Then
//! discard two cards.
// End of the generated card header.
// Provisional (unread 1fbf06e44aea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrilliantSpectrum
    .abilities(&[Ability::spell()
        .where_x()
        .joined(&[vellum_card::Join::StopThen])
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::ColorsSpent,
            },
            discard(you(), 2),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
