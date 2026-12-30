// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudkill {4}{B}{B}
//! Sorcery
//!
//! All creatures get -X/-X until end of turn, where X is the greatest mana value of a commander you
//! own on the battlefield or in the command zone.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::Greatest(Stat::ManaValue, &COMMANDERS_IN_PLAY_OR_COMMAND_ZONE);

pub static CARD: CardDef = Printed::Cloudkill
    .abilities(&[Ability::spell().effect(&modify(
        permanents(creature()),
        &[Modification::minus_pt_by(&X, &X)],
        Duration::EndOfTurn,
    ))])
    .card();
