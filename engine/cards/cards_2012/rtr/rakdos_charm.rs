// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Charm {B}{R}
//! Instant
//!
//! Choose one —
//! • Exile target player's graveyard.
//! • Destroy target artifact.
//! • Each creature deals 1 damage to its controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosCharm
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(1),
        &[
            Mode::new(
                &exile(graveyard_of(&target_player())),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &damage_by_each(permanents(creature()), OwnRecipient::Controller, 1),
                &[],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Rakdos Charm's creatures deal their damage at once, so life is lost once",
    )
    .interaction(&[names::VAMPIRE_SCRIVENER])
    .battlefield(
        P0,
        &[
            names::VAMPIRE_SCRIVENER,
            names::KOBOLDS_OF_KHER_KEEP,
            names::KOBOLDS_OF_KHER_KEEP,
            names::BADLANDS,
            names::BADLANDS,
        ],
    )
    .hand(P0, &[names::RAKDOS_CHARM])
    .actions(&[
        Action::cast(P0, names::RAKDOS_CHARM),
        Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 2 }),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::assert(Assertion::Life {
            player: P0,
            life: 17,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: names::VAMPIRE_SCRIVENER,
            kind: CounterKind::PlusOne,
            count: 1,
        }),
    ])];
}
