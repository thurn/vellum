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

    const TALENT: &str = Card::LilianasTalent;
    const WALKER: &str = Prop::Planeswalker;
    const SWAMPS: &[&str] = &[Card::Swamp, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Liliana's Talent destroys both creatures that damage an opposing planeswalker at once")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[TALENT])
            .battlefield(P0, SWAMPS)
            .battlefield(P0, &[Prop::Vanilla, Prop::GreenCreature])
            .battlefield(P1, &[WALKER])
            .actions(&[
                ME.casts(TALENT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                ME.attacks_with(Prop::GreenCreature),
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Graveyard, TALENT, 1),
            ]),
    ];
}
