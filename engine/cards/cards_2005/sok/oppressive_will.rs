// Generated from the card store by `just card header`: notes go below the end marker.
//! Oppressive Will {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1} for each card in your hand.
// End of the generated card header.
// Provisional (unread cbd264a0b184, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OppressiveWill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(
                Zone::Hand,
                &Players::You,
                Filter::Any,
            )))),
        ))])
    .card();
