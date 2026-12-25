// Generated from the card store by `just card header`: notes go below the end marker.
//! Biomass Mutation {X}{G/U}{G/U}
//! Instant
//!
//! Creatures you control have base power and toughness X/X until end of turn.
// End of the generated card header.
// Provisional (unread a4c40b97d841, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BiomassMutation
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::SetBasePt(&Amount::X, &Amount::X)],
        Duration::EndOfTurn,
    ))])
    .card();
