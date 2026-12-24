// Generated from the card store by `just card header`: notes go below the end marker.
//! Artistic Refusal {4}{U}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Choose one or both —
//! • Counter target spell.
//! • Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (unread 79c2b6e3796a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtisticRefusal
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(&counter(target()), &[TargetSpec::spell()]),
            Mode::new(&sequence(&[draw(you(), 2), discard(you(), 1)]), &[]),
        ],
    ))])
    .card();
