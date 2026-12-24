// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Infusion {U}{R}
//! Instant
//!
//! Look at the top four cards of your library. You may reveal an instant or sorcery card from among
//! them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Flashback {3}{U}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 16be3b805e69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneInfusion
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
        ]))),
        LibraryOrder::Random,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}{R}"),
        parts: &[],
    }])
    .card();
