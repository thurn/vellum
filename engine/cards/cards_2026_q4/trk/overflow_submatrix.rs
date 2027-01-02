// Generated from the card store by `just card header`: notes go below the end marker.
//! Overflow Submatrix {2}{B}
//! Artifact Creature — Borg, 3/3
//!
//! Once during each of your turns, you may cast an artifact creature spell from your graveyard. If
//! you cast a spell this way, that artifact creature enters with a finality counter on it. (If a
//! creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverflowSubmatrix
    .abilities(&[Ability::cast_from_graveyard_each_turn_entering(
        &Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]),
        CounterKind::Finality,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::OverflowSubmatrix;
    /// An artifact creature for {0}, and a creature that is no artifact.
    const ROBOT: &str = Prop::ColorlessCreature;
    const BEARS: &str = Card::GrizzlyBears;
    /// A spell in hand, so that its controller always has something to decide.
    const OTHER: &str = Prop::FlashCreature;

    const BASE: Scenario = Scenario::setup()
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("one artifact creature is cast from the graveyard")
            .permanents(P0, &[Permanent::new(SELF).sick()])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[OTHER])
            .graveyard(P0, &[ROBOT, ROBOT, BEARS])
            .actions(&[
                // Passing, the spell in hand and the artifact creature, but not the Bears.
                ME.deciding(DecisionKind::Priority, 3),
                ME.casts(ROBOT),
                Resolve,
                ME.counters(ROBOT, CounterKind::Finality, 1),
                // Passing and the spell in hand: the second artifact creature waits for another turn.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        BASE.titled("the permission returns on its controller's next turn")
            .permanents(P0, &[Permanent::new(SELF).sick()])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .graveyard(P0, &[ROBOT, ROBOT])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(ROBOT),
                Resolve,
                ME.controls(ROBOT, 2),
            ]),
        BASE.titled(
            "casting an artifact creature beside Muldrotha with Overflow Submatrix's permission adds a finality counter",
        )
        .interaction(&[Card::MuldrothaTheGravetide])
        .permanents(
            P0,
            &[
                Permanent::new(SELF).sick(),
                Permanent::new(Card::MuldrothaTheGravetide).sick(),
                Permanent::new(Card::Forest),
                Permanent::new(Card::Forest),
            ],
        )
        .graveyard(P0, &[ROBOT, BEARS])
        .actions(&[
            ME.casts(ROBOT),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, SELF),
            Resolve,
            ME.counters(ROBOT, CounterKind::Finality, 1),
            // Muldrotha's creature permission is still open.
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
        BASE.titled(
            "casting an artifact creature beside Muldrotha with Muldrotha's permission adds no finality counter and leaves Overflow Submatrix open",
        )
        .interaction(&[Card::MuldrothaTheGravetide, Card::Memnite])
        .permanents(
            P0,
            &[
                Permanent::new(SELF).sick(),
                Permanent::new(Card::MuldrothaTheGravetide).sick(),
            ],
        )
        .graveyard(P0, &[ROBOT, Card::Memnite])
        .actions(&[
            ME.casts(ROBOT),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, Card::MuldrothaTheGravetide),
            ME.chooses_named("Artifact"),
            Resolve,
            ME.counters(ROBOT, CounterKind::Finality, 0),
            // Overflow Submatrix is still open for the second artifact creature.
            ME.casts(Card::Memnite),
            ME.chooses(DecisionKind::ChooseObject, SELF),
            Resolve,
            ME.counters(Card::Memnite, CounterKind::Finality, 1),
        ]),
    ];
}
