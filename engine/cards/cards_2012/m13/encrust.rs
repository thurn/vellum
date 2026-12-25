// Generated from the card store by `just card header`: notes go below the end marker.
//! Encrust {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! Enchanted permanent doesn't untap during its controller's untap step and its activated abilities
//! can't be activated.
// End of the generated card header.
// Provisional (unread 95cb26953ac9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Encrust
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
