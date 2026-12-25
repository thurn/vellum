// Generated from the card store by `just card header`: notes go below the end marker.
//! Amnesia {3}{U}{U}{U}
//! Sorcery
//!
//! Target player reveals their hand and discards all nonland cards.
// End of the generated card header.
// Provisional (unread 204c9135e64f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Amnesia
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(cards_in(Zone::Hand, &target_player(), Filter::Any)),
            Effect::DiscardCards(cards_in(
                Zone::Hand,
                &target_player(),
                Filter::Not(&Filter::Types(Types::LAND)),
            )),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
