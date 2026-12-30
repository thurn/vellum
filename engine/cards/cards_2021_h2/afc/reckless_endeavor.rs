// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Endeavor {5}{R}{R}
//! Sorcery
//!
//! Roll two d12 and choose one result. Reckless Endeavor deals damage equal to that result to each
//! creature. Then create a number of Treasure tokens equal to the other result.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static DAMAGE_THEN_TREASURES: Effect = Effect::assign_pair(
    &Effect::DealDamage {
        to: Recipients::Permanents(permanents(creature())),
        amount: Amount::ThatMany,
    },
    &create_tokens_arriving(you(), &TREASURE, Amount::ThatMany, Arrival::NONE),
);

pub static CARD: CardDef = Printed::RecklessEndeavor
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: you(),
            count: Amount::Fixed(2),
            sides: 12,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then: &[DAMAGE_THEN_TREASURES],
        }))),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREASURES: &str = super::TREASURE.name;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[Card::RecklessEndeavor])
        .battlefield(P0, &[Card::Mountain; 7])
        .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
        .rolls(&[2, 5]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("the lower result is the damage and the higher one the Treasures")
            .actions(&[
                ME.casts(Card::RecklessEndeavor),
                Resolve,
                ME.deciding(DecisionKind::Mode, 2),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::GreenWhiteCreature, 1),
                ME.controls(TREASURES, 5),
            ]),
        SETUP
            .titled("the higher result is the damage and the lower one the Treasures")
            .actions(&[
                ME.casts(Card::RecklessEndeavor),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 5 }),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::GreenWhiteCreature, 0),
                ME.controls(TREASURES, 2),
            ]),
    ];
}
