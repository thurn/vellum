// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironsoul Enforcer {4}{W}
//! Artifact Creature — Human Samurai, 4/4
//!
//! Whenever this creature or a commander you control attacks alone, return target artifact card
//! from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::IronsoulEnforcer
    .abilities(&[Ability::triggered(&Trigger::attacks_alone(
        Subject::ThisOr(Filter::All(&[
            Filter::Commander,
            Filter::Whose(&Players::You),
        ])),
        Players::You,
    ))
    .target(&TargetSpec::graveyard_card(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ])))
    .effect(&return_to_battlefield(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A commander attacking alone returns an artifact card")
                .format(GameFormat::Commander)
                .commander(P0, Card::GrizzlyBears)
                .commander(P1, Card::EliteVanguard)
                .command_zone(P1, &[Card::EliteVanguard])
                .battlefield(P0, &[Card::IronsoulEnforcer, Card::GrizzlyBears])
                .graveyard(P0, &[Card::Ornithopter])
                .actions(&[
                    ME.attacks_with(Card::GrizzlyBears),
                    ME.done_attacking(),
                    Resolve,
                    ME.controls(Card::Ornithopter, 1),
                ]),
        ];
}
