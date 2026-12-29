// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstone Oracle {7}
//! Artifact Creature — Sphinx, 4/4
//!
//! Flying
//! When this creature enters, choose an opponent. If that player has more cards in hand than you,
//! draw cards equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Amount = Amount::Count(&hand_of(&Players::Chosen));
const YOURS: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef = Printed::SandstoneOracle
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        choose_value(you(), ChosenKind::Opponent),
        if_then(
            Condition::Compare(THEIRS, Comparison::MoreThan, YOURS),
            &Effect::Draw {
                player: you(),
                count: Amount::Difference(&THEIRS, &YOURS),
            },
        ),
    ]))])
    .card();
