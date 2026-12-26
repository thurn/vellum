// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo's Compleation {3}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant artifact, creature, or planeswalker
//! When this Aura enters, tap enchanted permanent. If it's an Equipment, unattach it.
//! Enchanted permanent loses all abilities and doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TamiyosCompleation
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            if_then(
                Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Equipment)),
                &Effect::Unattach(Objects::AttachedTo),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
