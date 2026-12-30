// Generated from the card store by `just card header`: notes go below the end marker.
//! Whim of Volrath {U}
//! Instant
//!
//! Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Change the text of target permanent by replacing all instances of one color word with another or
//! one basic land type with another until end of turn. (For example, you may change "nonred
//! creature" to "nongreen creature" or "plainswalk" to "swampwalk.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhimOfVolrath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&change_text(
            target(),
            TextWords::ColorsAndLandTypes,
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Buyback(mana("{2}"))])
    .card();
