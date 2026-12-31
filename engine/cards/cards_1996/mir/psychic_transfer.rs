// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Transfer {4}{U}
//! Sorcery
//!
//! If the difference between your life total and target player's life total is 5 or less, exchange
//! life totals with that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Amount = Amount::Life(Players::You);
const THEIRS: Amount = Amount::Life(target_player());

/// A difference is never less than zero, so it is read both ways round.
const CLOSE: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Difference(&YOURS, &THEIRS),
        Comparison::AtMost,
        Amount::Fixed(5),
    ),
    Condition::Compare(
        Amount::Difference(&THEIRS, &YOURS),
        Comparison::AtMost,
        Amount::Fixed(5),
    ),
]);

pub static CARD: CardDef = Printed::PsychicTransfer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_then(CLOSE, &exchange_life(target_player())))])
    .card();
