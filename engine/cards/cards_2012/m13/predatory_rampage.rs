// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Rampage {3}{G}{G}
//! Sorcery
//!
//! Creatures you control get +3/+3 until end of turn. Each creature your opponents control blocks
//! this turn if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEY_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::PredatoryRampage
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ),
        change_rule(&THEY_BLOCK, Duration::EndOfTurn),
    ]))])
    .card();
