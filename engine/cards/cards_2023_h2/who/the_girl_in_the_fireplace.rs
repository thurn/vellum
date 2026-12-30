// Generated from the card store by `just card header`: notes go below the end marker.
//! The Girl in the Fireplace {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 white Human Noble creature token with vanishing 3 and "Prevent all damage that
//! would be dealt to this token."
//! II — Create a 2/2 white Horse creature token with "Doctors you control have horsemanship." (They
//! can't be blocked except by creatures with horsemanship.)
//! III — Whenever a creature you control deals combat damage to a player this turn, time travel.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

// Token printings as made by: The Girl in the Fireplace
static HUMAN_NOBLE: CardDef = Token::HumanNobleToken
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::replacing(&Replacement::prevents_damage_matching(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        })),
    ])
    .card();
static HORSE: CardDef = Token::HorseToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Doctor),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HORSEMANSHIP)],
    })])
    .card();

pub static CARD: CardDef = Printed::TheGirlInTheFireplace
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &HUMAN_NOBLE, 1)),
        Ability::chapter(2).effect(&create_tokens(you(), &HORSE, 1)),
        Ability::chapter(3).effect(&grant_trigger(3)),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::A(creature_you_control()),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&time_travel()),
    ])
    .card()
    .creating(&[&HUMAN_NOBLE, &HORSE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIRL: &str = Card::TheGirlInTheFireplace;
    const TRAVEL: &str = Card::WibblyWobblyTimeyWimey;
    const NOBLE: &str = "Human Noble Token";
    const BEARER: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A Human Noble token that loses its last time counter is sacrificed")
            .interaction(&[TRAVEL])
            .battlefield(P0, &[Card::Island, Card::Island])
            .graveyard(P0, &[GIRL])
            .permanents(
                P0,
                &[Permanent::token(NOBLE).counters(CounterKind::Time, 1)],
            )
            .hand(P0, &[TRAVEL])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(TRAVEL),
                Resolve,
                ME.picks_up_to(NOBLE),
                ME.answers(DecisionKind::YesNo, Pick::No),
                stack(1),
                Resolve,
                ME.controls(NOBLE, 0),
            ]),
        Scenario::new("Each creature that connects after chapter III time travels on its own")
            .at(3, P0, TurnStep::Upkeep)
            .permanents(
                P0,
                &[
                    Permanent::new(GIRL).counters(CounterKind::Lore, 2),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(Prop::Flier),
                    Permanent::new(BEARER).counters(CounterKind::Time, 1),
                ],
            )
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::Flier),
                ME.chooses(DecisionKind::TriggerOrder, GIRL),
                Resolve,
                ME.picks_up_to(BEARER),
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.counters(BEARER, CounterKind::Time, 2),
                Resolve,
                ME.picks_up_to(BEARER),
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.counters(BEARER, CounterKind::Time, 3),
            ]),
    ];
}
