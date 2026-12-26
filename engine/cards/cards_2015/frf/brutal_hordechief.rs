// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Hordechief {3}{B}
//! Creature — Orc Warrior, 3/3
//!
//! Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.
//! {3}{R/W}{R/W}: Creatures your opponents control block this turn if able, and you choose how
//! those creatures block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures your opponents control block this turn if able, ..."
static THEY_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    when: When::AsUsual,
};

/// "... and you choose how those creatures block."
static YOU_CHOOSE: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::ChooseBlocks(Players::You),
    when: When::AsUsual,
};

/// "Whenever a creature you control attacks".
const YOURS_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BrutalHordechief
    .abilities(&[
        Ability::triggered(&YOURS_ATTACKS).effect(&sequence(&[
            lose_life(defending_player(), 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::mana(mana("{3}{R/W}{R/W}"))).effect(&sequence(&[
            change_rule(&THEY_BLOCK, Duration::EndOfTurn),
            change_rule(&YOU_CHOOSE, Duration::EndOfTurn),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
