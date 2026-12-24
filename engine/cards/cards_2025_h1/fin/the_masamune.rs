// Generated from the card store by `just card header`: notes go below the end marker.
//! The Masamune {3}
//! Legendary Artifact — Equipment
//!
//! As long as equipped creature is attacking, it has first strike and must be blocked if able.
//! Equipped creature has "If a creature dying causes a triggered ability of this creature or an
//! emblem you own to trigger, that ability triggers an additional time."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHILE_IT_ATTACKS: Condition = Condition::Is(Objects::AttachedTo, Filter::Attacking);

/// "If a creature dying causes a triggered ability of this creature or an emblem you own to
/// trigger, that ability triggers an additional time."
static DYING_TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::ThisOrYourEmblem,
        cause: TriggerCause::CreatureDying,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TheMasamune
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(WHILE_IT_ATTACKS),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .only_if(&WHILE_IT_ATTACKS)
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::rule_change(&DYING_TRIGGERS_AGAIN)])
    .card();
