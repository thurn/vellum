// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa's Disdain {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1} for each card in your graveyard.
// End of the generated card header.
// Provisional (unread 096db589772f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshasasDisdain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Any,
            )))),
        ))])
    .card();
