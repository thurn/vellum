// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Spectrum {3}{U}
//! Sorcery
//!
//! Converge — Draw X cards, where X is the number of colors of mana spent to cast this spell. Then
//! discard two cards.
// End of the generated card header.
// Provisional (unread bf657b6abcbb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrilliantSpectrum
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Paid(PaidAmount::ColorsSpent),
        },
        discard(you(), 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
