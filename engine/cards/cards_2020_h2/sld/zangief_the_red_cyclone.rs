// Generated from the card store by `just card header`: notes go below the end marker.
//! Zangief, the Red Cyclone {2}{B}{R}{G}
//! Legendary Creature — Human Warrior, 7/4
//!
//! Zangief, the Red Cyclone must be blocked if able.
//! Iron Muscle — As long as it's your turn, Zangief has indestructible.
//! Spinning Piledriver — Whenever Zangief deals damage to a creature, if that creature was dealt
//! excess damage this turn, that creature's controller sacrifices a noncreature, nonland permanent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ZangiefTheRedCyclone
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::This,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .only_if(&Condition::ReceivedExcessThisTurn(Objects::TriggeredOn))
        .effect(&sacrifice_chosen(
            controller_of(that_card()),
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
            ]),
            1,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[
        FlavorWord::new(1, "Iron Muscle"),
        FlavorWord::new(2, "Spinning Piledriver"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZANGIEF: &str = Card::ZangiefTheRedCyclone;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zangief must be blocked, and his excess damage costs a permanent")
            .battlefield(P0, &[ZANGIEF])
            .battlefield(P1, &[Prop::Vanilla, Prop::Equipment, Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZANGIEF),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
                THEM.controls(Card::Forest, 1),
                ME.controls(ZANGIEF, 1),
            ]),
        // 7 damage is lethal to a creature with toughness 7, and no more than lethal.
        Scenario::new("Zangief's lethal damage is not excess damage")
            .battlefield(P0, &[ZANGIEF])
            .battlefield(P1, &[Prop::Equipment])
            .permanents(
                P1,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 5)],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZANGIEF),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.controls(Prop::Equipment, 1),
            ]),
        // Zangief's 7 and the Bear's 2 are one event, whichever is worked out first: 9 damage to
        // a creature with toughness 8.
        Scenario::new("Zangief's trigger counts the excess of all the damage dealt with his")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ZANGIEF, Prop::GreenCreature])
            .battlefield(P1, &[Prop::Equipment])
            .permanents(
                P1,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 7)],
            )
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, ZANGIEF),
                ME.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::DamageDivision, ZANGIEF),
                THEM.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
            ]),
    ];
}
