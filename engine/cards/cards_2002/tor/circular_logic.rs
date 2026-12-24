// Generated from the card store by `just card header`: notes go below the end marker.
//! Circular Logic {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {1} for each card in your graveyard.
//! Madness {U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 30d3c75e8bd0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircularLogic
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
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{U}"))])
    .card();
