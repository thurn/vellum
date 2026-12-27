// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentry Oak {4}{W}
//! Creature — Treefolk Warrior, 3/5
//!
//! Defender
//! At the beginning of combat on your turn, you may clash with an opponent. If you win, this
//! creature gets +2/+0 and loses defender until end of turn. (Each clashing player reveals the top
//! card of their library, then puts that card on their choice of the top or bottom. A player wins
//! if their card had a greater mana value.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentryOak
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(&may(
            you(),
            &sequence(&[
                clash_with_an_opponent(),
                if_then(
                    if_you_win_the_clash(),
                    &modify(
                        this(),
                        &[
                            Modification::ModifyPt(2, 0),
                            Modification::LoseKeywords(Keywords::DEFENDER),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
