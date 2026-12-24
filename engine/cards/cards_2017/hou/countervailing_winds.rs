// Generated from the card store by `just card header`: notes go below the end marker.
//! Countervailing Winds {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1} for each card in your graveyard.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 72b65b647e23: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CountervailingWinds
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Any,
                )))),
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
