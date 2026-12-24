// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin, Grand Arbiter {1}{W}{U}
//! Legendary Planeswalker — Dovin, loyalty 3
//!
//! +1: Until end of turn, whenever a creature you control deals combat damage to a player, put a
//! loyalty counter on Dovin.
//! −1: Create a 1/1 colorless Thopter artifact creature token with flying. You gain 1 life.
//! −7: Look at the top ten cards of your library. Put three of them into your hand and the rest on
//! the bottom of your library in a random order.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo};

// Token printings as made by: Dovin, Grand Arbiter
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DovinGrandArbiter
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&grant_trigger(3)),
        Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
            create_tokens(you(), &THOPTER, 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&dig(
            you(),
            10,
            taken_into_hand(3),
            LibraryOrder::Random,
        )),
        Ability::triggered(
            &Trigger::deals_damage(
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                Dealing::Combat,
                DealtTo::Player,
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&add_counters(this(), CounterKind::Loyalty, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOVIN: &str = Card::DovinGrandArbiter;

    pub const SCENARIOS: &[Scenario] = &[
        // One loyalty counter for the creature that connects, on top of the +1.
        Scenario::new("Dovin gains loyalty when your creature deals combat damage")
            .permanents(
                P0,
                &[Permanent::new(DOVIN).counters(CounterKind::Loyalty, 3)],
            )
            .battlefield(P0, &[Prop::Vanilla])
            .actions(&[
                ME.activates(DOVIN, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.has_loyalty(DOVIN, 5),
            ]),
    ];
}
