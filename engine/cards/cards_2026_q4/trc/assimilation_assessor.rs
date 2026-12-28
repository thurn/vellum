// Generated from the card store by `just card header`: notes go below the end marker.
//! Assimilation Assessor {4}{B}
//! Artifact Creature — Borg, 5/5
//!
//! When this creature enters, exile target opponent's graveyard.
//! Whenever this creature attacks, assimilate a creature card exiled with it. (Put it onto the
//! battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all
//! other creature types.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssimilationAssessor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&exile_linked(graveyard_of(&target_player()))),
        whenever_attacks(&sequence(&[
            choose(
                you(),
                matching(&exiled_with_this(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            assimilate(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASSESSOR: &str = Card::AssimilationAssessor;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Attacking assimilates a creature card it exiled")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Fervor,
                    ],
                )
                .hand(P0, &[ASSESSOR])
                .graveyard(P1, &[BEARS, Card::Shock])
                .interaction(&[Card::Fervor, Card::Shock])
                .actions(&[
                    ME.casts(ASSESSOR),
                    Resolve,
                    Resolve,
                    THEM.has_cards(Zone::Exile, 2),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(ASSESSOR),
                    Resolve,
                    THEM.has(Zone::Battlefield, BEARS, 1),
                    THEM.has(Zone::Exile, Card::Shock, 1),
                ]),
        ];
}
