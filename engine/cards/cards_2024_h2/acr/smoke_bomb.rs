// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoke Bomb {3}
//! Artifact
//!
//! Flash
//! All creatures have shroud. (They can't be the targets of spells or abilities.)
//! At the beginning of your upkeep, sacrifice this artifact. When you do, target creature you
//! control can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SmokeBomb
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&change_rule(&UNBLOCKABLE, Duration::EndOfTurn)),
    ])
    .card();
