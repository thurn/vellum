// Generated from the card store by `just card header`: notes go below the end marker.
//! Balance of Power {3}{U}{U}
//! Sorcery
//!
//! If target opponent has more cards in hand than you, draw cards equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Amount = Amount::Count(&hand_of(&target_player()));
const YOURS: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef = Printed::BalanceOfPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&if_then(
            Condition::Compare(THEIRS, Comparison::MoreThan, YOURS),
            &Effect::Draw {
                player: you(),
                count: Amount::Difference(&THEIRS, &YOURS),
            },
        ))])
    .card();
