// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm, Windrider {1}{G}{W}{W}
//! Legendary Creature — Mutant Hero, 4/4
//!
//! Flying
//! Creatures with flying can't attack you or block creatures you control.
//! Whenever you cast a spell that targets one or more creatures, those creatures gain flying until
//! end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WITH_FLYING: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Keywords(Keywords::FLYING),
]));

/// "Those creatures": the creatures among the targets of the spell the ability triggered on.
const ITS_CREATURES: Objects = Objects::Matching(&Objects::Carried, creature());

pub static CARD: CardDef = Printed::StormWindrider
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYou(WITH_FLYING),
            when: When::Never,
        }),
        Ability::rule_change(&blocked_by(
            permanents(creature_you_control()),
            BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(creature())),
                only: false,
            },
        ))
        .effect(&modify(
            ITS_CREATURES,
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
