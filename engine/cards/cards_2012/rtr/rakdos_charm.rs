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
                &damage_by_each(
                    permanents(Filter::Types(Types::CREATURE)),
                    OwnRecipient::Controller,
                    1,
                ),
                &[],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::RakdosCharm;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each creature's damage is one life loss for its controller")
                .interaction(&[Card::VampireScrivener])
                .battlefield(P0, &[Card::VampireScrivener, Card::Swamp, Card::Mountain])
                .permanents(P0, &[Permanent::new(Prop::Vanilla)])
                .hand(P0, &[SPELL])
                .actions(&[
                    ME.casts(SPELL),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                    Resolve,
                    Resolve,
                    Player(P0).life(18),
                    Player(P0).counters(Card::VampireScrivener, CounterKind::PlusOne, 1),
                ]),
        ];
}
