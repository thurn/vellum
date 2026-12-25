// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut of the Profits {X}{B}{B}
//! Sorcery
//!
//! Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When
//! you do, copy this spell.)
//! You draw X cards and you lose X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutOfTheProfits
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        Effect::LoseLife {
            player: you(),
            amount: Amount::X,
        },
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .casting(&[CastingOption::Casualty(3)])
    .card();
