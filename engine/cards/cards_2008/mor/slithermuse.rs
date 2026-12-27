// Generated from the card store by `just card header`: notes go below the end marker.
//! Slithermuse {2}{U}{U}
//! Creature — Elemental, 3/3
//!
//! When this creature leaves the battlefield, choose an opponent. If that player has more cards in
//! hand than you, draw cards equal to the difference.
//! Evoke {3}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Amount = Amount::Count(&hand_of(&Players::Chosen));
const YOURS: Amount = Amount::Count(&hand_of(&Players::You));
pub static CARD: CardDef = Printed::Slithermuse
    .abilities(&[
        when_leaves(&sequence(&[
            choose_value(you(), ChosenKind::Opponent),
            if_then(
                Condition::Compare(THEIRS, Comparison::MoreThan, YOURS),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Difference(&THEIRS, &YOURS),
                },
            ),
        ])),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();
