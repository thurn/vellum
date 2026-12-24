// Generated from the card store by `just card header`: notes go below the end marker.
//! Firion, Wild Rose Warrior {2}{R}
//! Legendary Creature — Human Rebel Warrior, 3/3
//!
//! Equipped creatures you control have haste.
//! Whenever a nontoken Equipment you control enters, create a token that's a copy of it, except it
//! has "This Equipment's equip abilities cost {2} less to activate." Sacrifice that token at the
//! beginning of the next upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::FirionWildRoseWarrior
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[creature(), yours(), Filter::Equipped]),
            },
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                nontoken(),
                yours(),
            ])),
        ))
        .effect(&sequence(&[
            create_copy_except(you(), Objects::TriggeredOn, ExceptIx::new(0)),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .grants(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::You,
        AbilityCost {
            sources: AbilitySources::Matching(Filter::OneOf(&Objects::This)),
            mana_abilities: false,
            less: 2,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::Equip,
            targeting: None,
        },
    ))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
