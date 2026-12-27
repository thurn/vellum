// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel's Grace {W}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! You can't lose the game this turn and your opponents can't win the game this turn. Until end of
//! turn, damage that would reduce your life total to less than 1 reduces it to 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelsGrace
    .abilities(&[
        Ability::split_second(),
        Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::Player(PlayerRules::CANT_WIN_GAME),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            replace_until(&Replacement::damage_life_floor(1), Duration::EndOfTurn),
        ])),
    ])
    .card();
