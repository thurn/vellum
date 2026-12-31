// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Cry {2}{R}
//! Sorcery
//!
//! Target opponent chooses a creature they control. Other creatures they control can't block this
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creatures they control can't block this turn."
static OTHERS_CANT_BLOCK: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::Block(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&those())),
        Filter::Whose(&Players::You),
    ]))),
    when: When::Never,
};

pub static CARD: CardDef = Printed::GoblinWarCry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            change_rule(&OTHERS_CANT_BLOCK, Duration::EndOfTurn),
        ]))])
    .card();
