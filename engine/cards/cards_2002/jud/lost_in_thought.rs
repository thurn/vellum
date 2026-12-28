// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in Thought {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block, and its activated abilities can't be activated. Its
//! controller may exile three cards from their graveyard for that player to ignore this effect
//! until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostInThought
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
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
        Ability::pay_to_ignore_as_enchanted(Cost::of_parts(&[CostPart::exile(
            3,
            Zone::Graveyard,
            Filter::Any,
        )]))
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Paying for one Aura leaves the other's ban on the other creature.
        Scenario::new("paying to ignore one Lost in Thought frees only that creature's abilities")
            .interaction(&[Card::ProdigalSorcerer, Card::MotherOfRunes])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .battlefield(P1, &[Card::ProdigalSorcerer, Card::MotherOfRunes])
            .hand(P0, &[Card::LostInThought, Card::LostInThought])
            .graveyard(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(Card::LostInThought),
                ME.targets(Card::ProdigalSorcerer),
                Resolve,
                ME.casts(Card::LostInThought),
                ME.targets(Card::MotherOfRunes),
                Resolve,
                ME.passes(),
                THEM.can_activate(Card::ProdigalSorcerer, false),
                THEM.can_activate(Card::MotherOfRunes, false),
                THEM.activates(Card::LostInThought, 3),
                THEM.has(Zone::Exile, Card::Forest, 3),
                THEM.can_activate(Card::ProdigalSorcerer, true),
                THEM.can_activate(Card::MotherOfRunes, false),
            ]),
    ];
}
