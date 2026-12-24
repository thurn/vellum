// Generated from the card store by `just card header`: notes go below the end marker.
//! Footbottom Feast {2}{B}
//! Instant
//!
//! Put any number of target creature cards from your graveyard on top of your library.
//! Draw a card.
// End of the generated card header.
// Provisional (unread faf6acb6fac6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootbottomFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            draw(you(), 1),
        ]))])
    .card();
