// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Overload {3}{U}
//! Enchantment — Aura
//!
//! Enchant permanent
//! When this Aura enters, tap enchanted permanent.
//! Enchanted permanent doesn't untap during its controller's untap step.
//! Enchanted permanent has "Discard two artifact cards: Untap this permanent."
// End of the generated card header.
// Provisional (unread 91511a5649c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::PsychicOverload
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Discard,
        Chosen {
            zone: Zone::Hand,
            filter: Filter::Types(Types::ARTIFACT),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .effect(&Effect::Untap(this()))])
    .card();
