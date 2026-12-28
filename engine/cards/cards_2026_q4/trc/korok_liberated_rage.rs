// Generated from the card store by `just card header`: notes go below the end marker.
//! Korok, Liberated Rage {3}{W}
//! Legendary Artifact Creature — Klingon Borg, 2/2
//!
//! Battlefront — Whenever Korok attacks, creatures you control get +X/+X until end of turn, where X
//! is the number of opponents you attacked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);

pub static CARD: CardDef = Printed::KorokLiberatedRage
    .abilities(&[whenever_attacks(&modify(
        permanents(creature_you_control()),
        &[Modification::plus_pt_by(&X, &X)],
        Duration::EndOfTurn,
    ))])
    .card();
