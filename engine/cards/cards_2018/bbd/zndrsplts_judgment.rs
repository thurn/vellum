// Generated from the card store by `just card header`: notes go below the end marker.
//! Zndrsplt's Judgment {4}{U}
//! Sorcery
//!
//! For each player, choose friend or foe. Each friend creates a token that's a copy of a creature
//! they control. Each foe returns a creature they control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FRIENDS: Players = Players::WithNumber(NumberRank::Chose(0));
const FOES: Players = Players::WithNumber(NumberRank::Chose(1));

/// "A creature they control": each of `players` chooses theirs before any of them is acted on.
const fn a_creature_of(players: Players) -> Effect {
    Effect::Choice(ChoiceEffect::EachChoosesOwn {
        players,
        among: creature(),
    })
}

pub static CARD: CardDef = Printed::ZndrspltsJudgment
    .abilities(&[Ability::spell().effect(&Effect::collect_options(
        each_player(),
        you(),
        &["friend", "foe"],
        &[
            sequence(&[
                a_creature_of(FRIENDS),
                Effect::Choice(ChoiceEffect::CreateCopiesForControllers { of: those() }),
            ]),
            sequence(&[a_creature_of(FOES), return_to_hand(those())]),
        ],
    ))])
    .card();
