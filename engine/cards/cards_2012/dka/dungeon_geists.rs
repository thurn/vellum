// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Geists {2}{U}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's untap step for as long as you control this creature.
// End of the generated card header.
// Provisional (unread 1b24a3a2b307, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungeonGeists
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(target()),
                    when: When::Never,
                },
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ]))])
    .card();
