// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Ride {R}
//! Sorcery
//!
//! Target creature gets +3/+0 and gains haste until end of turn.
//! Harmonize {4}{R} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildRide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::harmonize(mana("{4}{R}"))])
    .card();
