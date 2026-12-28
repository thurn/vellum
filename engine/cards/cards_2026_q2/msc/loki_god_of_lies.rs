// Generated from the card store by `just card header`: notes go below the end marker.
//! Loki, God of Lies {1}{R}{R}
//! Legendary Creature — God Sorcerer Villain, 3/3
//!
//! Whenever you cast a spell that targets only a single creature, gain control of that creature
//! until end of turn. If it's your turn, untap that creature and it gains haste until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever you cast a spell that targets only a single creature".
const AIMED_AT_ONE: Trigger = Trigger::casts(
    Players::You,
    Filter::Targets {
        what: &Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        }),
        only: true,
    },
);

const THAT_CREATURE: Objects = Objects::TriggeringSpellTarget;

pub static CARD: CardDef = Printed::LokiGodOfLies
    .abilities(&[Ability::triggered(&AIMED_AT_ONE).effect(&sequence(&[
        modify(THAT_CREATURE, &[Modification::Control], Duration::EndOfTurn),
        if_then(
            Condition::TurnOf(Players::You),
            &sequence(&[
                Effect::Untap(THAT_CREATURE),
                modify(
                    THAT_CREATURE,
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(3, Reference::It)])])
    .card();
