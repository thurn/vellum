// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanizing Tenor {3}{R}
//! Creature — Klingon Performer, 4/3
//!
//! Menace
//! Battlefront — Whenever this creature attacks, goad up to X target creatures, where X is the
//! number of opponents you attacked this turn. (Until your next turn, those creatures attack each
//! combat if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);

pub static CARD: CardDef = Printed::GalvanizingTenor
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&goad(target())).target(&TargetSpec::up_to_amount(
            &X,
            TargetKind::Permanent,
            creature(),
        )),
    ])
    .card();
