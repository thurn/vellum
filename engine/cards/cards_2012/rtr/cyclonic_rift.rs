// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclonic Rift {1}{U}
//! Instant
//!
//! Return target nonland permanent you don't control to its owner's hand.
//! Overload {6}{U} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::CyclonicRift
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&return_to_hand(target())),
        Ability::spell().effect(&return_to_hand(permanents(FILTER))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::overload(mana("{6}{U}"), 1)])
    .card();
