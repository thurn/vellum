// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Beast {3}{B}
//! Creature — Beast, 2/4
//!
//! As long as this creature is untapped, noncreature artifacts you control can't be enchanted, they
//! have indestructible, and other players can't gain control of them. This effect doesn't remove
//! Auras already attached to those artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as this creature is untapped".
const UNTAPPED: Condition = Condition::Is(this(), Filter::Not(&Filter::Tapped));
/// "Noncreature artifacts you control".
const KEPT: Objects = permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GuardianBeast
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BecomeEnchanted(KEPT),
            when: When::Never,
        })
        .only_if(&UNTAPPED),
        Ability::static_ability(&LayerSpec {
            affected: KEPT,
            condition: Some(UNTAPPED),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::GainControl(KEPT),
            when: When::Never,
        })
        .only_if(&UNTAPPED),
    ])
    .card();
