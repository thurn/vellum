// Generated from the card store by `just card header`: notes go below the end marker.
//! Kardur, Doomscourge {2}{B}{R}
//! Legendary Creature — Demon Berserker, 4/3
//!
//! When Kardur enters, until your next turn, creatures your opponents control attack each combat if
//! able and attack a player other than you if able.
//! Whenever an attacking creature dies, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_OTHERS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttacksOthersIfAble(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    when: When::AsUsual,
};

const AN_ATTACKER_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Attacking,
    ])),
);

pub static CARD: CardDef = Printed::KardurDoomscourge
    .abilities(&[
        when_enters(&change_rule(&ATTACKS_OTHERS, Duration::UntilYourNextTurn)),
        Ability::triggered(&AN_ATTACKER_DIES).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KARDUR: &str = Card::KardurDoomscourge;

    pub const SCENARIOS: &[Scenario] = &[
        // The Flier that dies is a blocker, so only the attacker's death drains.
        Scenario::new("Kardur drains for an attacker that dies and not for its blocker")
            .battlefield(P0, &[KARDUR, Prop::Vanilla])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::CombatDamage),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                stack(1),
                Resolve,
                ME.life(21),
                THEM.life(19),
            ]),
    ];
}
