// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerulean Wisps {U}
//! Instant
//!
//! Target creature becomes blue until end of turn. Untap that creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 7d57e6b03147, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeruleanWisps
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::SetColors(Colors::BLUE)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
            draw(you(), 1),
        ]))])
    .card();
