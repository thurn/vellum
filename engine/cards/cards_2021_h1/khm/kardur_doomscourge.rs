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
