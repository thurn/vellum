// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominion Saboteur {4}{U}
//! Creature — Shapeshifter, 3/3
//!
//! You may have this creature enter as a copy of any artifact or creature on the battlefield,
//! except it isn't legendary. If you do, it enters with additional counters on it equal to the same
//! number and kinds of counters the copied permanent has on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NOT_LEGENDARY: CopyException =
    CopyException(&[CopyChange::WithoutSupertypes(Supertypes::LEGENDARY)]);

pub static CARD: CardDef = Printed::DominionSaboteur
    .abilities(&[Ability::replacing(
        &Replacement::enter_as_copy_with_its_counters(
            &Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            Some(ExceptIx::new(0)),
        ),
    )])
    .excepts(&[NOT_LEGENDARY])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SABOTEUR: &str = Card::DominionSaboteur;
    const BEAR: &str = Card::WalkingCorpse;
    const LEGEND: &str = Card::IsamaruHoundOfKonda;
    const SCALES: &str = Card::HardenedScales;

    const LANDS: &[&str] = &[Card::Island; 5];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dominion Saboteur enters with the counters the copied creature has")
            .interaction(&[BEAR])
            .hand(P0, &[SABOTEUR])
            .battlefield(P0, LANDS)
            .permanents(
                P1,
                &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 2)],
            )
            .actions(&[
                ME.casts(SABOTEUR),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.pt(BEAR, 4, 4),
                ME.counters(BEAR, CounterKind::PlusOne, 2),
                THEM.counters(BEAR, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Dominion Saboteur copies a legendary creature and both stay")
            .interaction(&[LEGEND])
            .hand(P0, &[SABOTEUR])
            .battlefield(P0, LANDS)
            .permanents(P0, &[Permanent::new(LEGEND)])
            .actions(&[
                ME.casts(SABOTEUR),
                Resolve,
                ME.picks_up_to(LEGEND),
                ME.controls(LEGEND, 2),
            ]),
        Scenario::new("Hardened Scales adds to the +1/+1 counters Dominion Saboteur copies")
            .interaction(&[BEAR, SCALES])
            .hand(P0, &[SABOTEUR])
            .battlefield(P0, LANDS)
            .permanents(P0, &[Permanent::new(SCALES)])
            .permanents(
                P1,
                &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(SABOTEUR),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.counters(BEAR, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Dominion Saboteur that copies nothing has no counters")
            .interaction(&[BEAR])
            .hand(P0, &[SABOTEUR])
            .battlefield(P0, LANDS)
            .permanents(
                P1,
                &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(SABOTEUR),
                Resolve,
                ME.done_picking(),
                ME.controls(SABOTEUR, 1),
                ME.pt(SABOTEUR, 3, 3),
            ]),
    ];
}
