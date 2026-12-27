// Generated from the card store by `just card header`: notes go below the end marker.
//! Even the Odds {2}{W}
//! Instant
//!
//! Cast this spell only if you control fewer creatures than each opponent.
//! Create three 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Even the Odds
static SOLDIER: CardDef = Token::SoldierToken.card();

const YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

/// "Fewer creatures than each opponent": fewer than the fewest any opponent controls, each
/// opponent counting their own.
const FEWER_THAN_EACH_OPPONENT: Condition = Condition::Compare(
    YOUR_CREATURES,
    Comparison::LessThan,
    Amount::Fewest(Players::EachOpponent, &YOUR_CREATURES),
);

pub static CARD: CardDef = Printed::EvenTheOdds
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 3))])
    .cast_only_if(&FEWER_THAN_EACH_OPPONENT)
    .card()
    .creating(&[&SOLDIER]);
