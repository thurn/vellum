// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath, the Flame-Chained {3}{B}{R}
//! Legendary Planeswalker — Angrath, loyalty 4
//!
//! +1: Each opponent discards a card and loses 2 life.
//! −3: Gain control of target creature until end of turn. Untap it. It gains haste until end of
//! turn. Sacrifice it at the beginning of the next end step if it has mana value 3 or less.
//! −8: Each opponent loses life equal to the number of cards in their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngrathTheFlameChained
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            discard(each_opponent(), 1),
            lose_life(each_opponent(), 2),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(3, target()),
            ])),
        Ability::activated(Cost::loyalty(-8)).effect(&for_each_player(
            each_opponent(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::ThatPlayer,
                    Filter::Any,
                )),
            },
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::Is(carried_objects_you_control(), mana_value_at_most(3)),
                &sacrifice(carried_objects_you_control()),
            ),
        ),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
