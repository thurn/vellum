// Generated from the card store by `just card header`: notes go below the end marker.
//! Ares, God of War {1}{B}{R}
//! Legendary Creature — God Warrior Villain, 4/3
//!
//! Ares attacks each combat if able.
//! Whenever an attacking creature you control dies, return that card to its owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AN_ATTACKER_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[creature(), yours(), Filter::Attacking])),
);

pub static CARD: CardDef = Printed::AresGodOfWar
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&AN_ATTACKER_DIES)
            .effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARES: &str = Card::AresGodOfWar;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ares returns another attacker that a blocker killed")
            .battlefield(P0, &[ARES, Prop::Vanilla])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.life(16),
            ]),
        Scenario::new("Ares returns itself when it dies attacking")
            .battlefield(P0, &[ARES])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, ARES, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
