// Generated from the card store by `just card header`: notes go below the end marker.
//! Rescue from the Underworld {4}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Choose target creature card in your graveyard. Return that card and the sacrificed card to the
//! battlefield under your control at the beginning of your next upkeep. Exile Rescue from the
//! Underworld.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RescueFromTheUnderworld
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ])))
            .effect(&sequence(&[
                delay_with(
                    1,
                    Objects::And(&target(), &Objects::Paid(CostAction::Sacrifice)),
                ),
                exile(this()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
            &put_onto_battlefield(&onto_battlefield_under(carried_object(), Players::You)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESCUE: &str = Card::RescueFromTheUnderworld;

    const SETUP: Scenario = Scenario::new("")
        .hand(P0, &[RESCUE])
        .graveyard(P0, &[Prop::Flier])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("the target and the sacrificed card return together at the next upkeep")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                ],
            )
            .actions(&[
                ME.casts(RESCUE),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                Resolve,
                ME.has(Zone::Exile, RESCUE, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.controls(Prop::Flier, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        SETUP
            .titled("a sacrificed token does not return, and the target does")
            .interaction(&[Card::StaffOfTheStoryteller])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::StaffOfTheStoryteller,
                ],
            )
            .permanents(P0, &[Permanent::token("Spirit Token")])
            .actions(&[
                ME.casts(RESCUE),
                ME.controls("Spirit Token", 0),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls(Prop::Flier, 1),
                ME.controls("Spirit Token", 0),
            ]),
    ];
}
