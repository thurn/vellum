// Generated from the card store by `just card header`: notes go below the end marker.
//! Stunning Strike {2}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, tap enchanted creature and remove it from combat.
//! As long as enchanted creature isn't legendary, it doesn't untap during its controller's untap
//! step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, Objects};

static NOT_LEGENDARY: Condition = Condition::Is(
    Objects::AttachedTo,
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
);

pub static CARD: CardDef = Printed::StunningStrike
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                Objects::AttachedTo,
            ))),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&NOT_LEGENDARY),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(2, Reference::It)])])
    .card();
