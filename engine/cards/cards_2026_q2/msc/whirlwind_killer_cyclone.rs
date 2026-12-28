// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind, Killer Cyclone {2}{R}
//! Legendary Creature — Mutant Villain, 2/3
//!
//! Haste
//! Whenever one or more creatures you control that entered this turn attack a player, target
//! creature that player controls can't block this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static NO_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(target()),
    when: When::Never,
};

pub static CARD: CardDef = Printed::WhirlwindKillerCyclone
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::attack_with(
                Players::You,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnteredThisTurn]),
                Declared::at_least(1).at_player(),
            )
        },
    )
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::ThatPlayer),
        ]),
    ))
    .effect(&change_rule(&NO_BLOCK, Duration::EndOfTurn))])
    .card();
