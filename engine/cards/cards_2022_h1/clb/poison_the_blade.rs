// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison the Blade {1}{G}
//! Instant
//!
//! Target creature gains deathtouch until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 61d51108c482, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonTheBlade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
