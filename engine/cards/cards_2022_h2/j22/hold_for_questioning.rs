// Generated from the card store by `just card header`: notes go below the end marker.
//! Hold for Questioning {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature or planeswalker
//! When this Aura enters, tap enchanted permanent and investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! Enchanted permanent doesn't untap during its controller's untap step and its activated abilities
//! can't be activated.
// End of the generated card header.
// Provisional (unread 639de905b981, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::HoldForQuestioning
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]))),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            investigate(),
        ]))
        .joined(&[vellum_card::Join::And]),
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
    .card()
    .creating(&[&crate::tokens::CLUE]);
