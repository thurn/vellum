// Generated from the card store by `just card header`: notes go below the end marker.
//! Will Riker, First in the Field {3}{R}
//! Legendary Creature — Human Officer, 4/3
//!
//! At the beginning of combat on your turn, reveal cards from the top of your library until you
//! reveal two land cards. Put those land cards onto the battlefield and the rest on the bottom of
//! your library in a random order. Sacrifice those lands at the beginning of your next end step.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillRikerFirstInTheField
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                reveal_until_then(
                    you(),
                    land(),
                    &Revealed::new(
                        PutTo::Battlefield { tapped: false },
                        LibraryRest::Bottom(LibraryOrder::Random),
                    )
                    .matching(2),
                ),
                delay_with(1, those()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Both revealed lands enter and are sacrificed at the next end step")
                .battlefield(P0, &[Card::WillRikerFirstInTheField])
                .library(
                    P0,
                    &[Prop::Vanilla, Card::Forest, Prop::Vanilla, Card::Mountain],
                )
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    Resolve,
                    ME.controls(Card::Forest, 1),
                    ME.controls(Card::Mountain, 1),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                    ME.has(Zone::Graveyard, Card::Mountain, 1),
                ]),
        ];
}
