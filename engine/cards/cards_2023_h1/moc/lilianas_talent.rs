// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Talent {B}{B}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[−8]: Put all creature cards from all graveyards onto the
//! battlefield under your control."
//! Whenever a creature deals damage to enchanted planeswalker, destroy that creature.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const PLANESWALKER: Filter = Filter::Types(Types::PLANESWALKER);

pub static CARD: CardDef = Printed::LilianasTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(PLANESWALKER)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(creature()),
            Dealing::Any,
            DealtTo::Permanent(&Filter::OneOf(&Objects::AttachedTo)),
        ))
        .effect(&destroy(Objects::TriggeredDealer)),
    ])
    .grants(&[
        Ability::activated(Cost::loyalty(-8)).effect(&put_onto_battlefield(
            &onto_battlefield_under(
                Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Types(Types::CREATURE),
                },
                you(),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
