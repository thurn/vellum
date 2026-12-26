// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Fleet Boarder {2}{B}
//! Creature — Orc Pirate, 3/3
//!
//! When this creature enters, you lose 2 life unless you control another Pirate.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::FathomFleetBoarder
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&if_then(
        Condition::Not(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        &lose_life(you(), 2),
    ))])
    .wordings(&[Wording::of(0).says_you()])
    .card();
