// Generated from the card store by `just card header`: notes go below the end marker.
//! Teysa Karlov {2}{W}{B}
//! Legendary Creature — Human Advisor, 2/4
//!
//! If a creature dying causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
//! Creature tokens you control have vigilance and lifelink.
// End of the generated card header.
// Provisional (unread 208aa329d993, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeysaKarlov
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::CreatureDying,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::LIFELINK),
            )],
        }),
    ])
    .card();
