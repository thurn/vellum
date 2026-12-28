// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Affinity {2}{G}
//! Instant
//!
//! All lands become 2/2 creatures until end of turn. They're still lands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalAffinity
    .abilities(&[Ability::spell().effect(&modify(
        permanents(land()),
        &[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddTypes(Types::CREATURE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
