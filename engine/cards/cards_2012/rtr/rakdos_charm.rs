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

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Rakdos Charm's creatures deal their damage at once, so Angelheart Vial triggers once",
        )
        .interaction(&[Card::AngelheartVial])
        .battlefield(
            P0,
            &[
                Card::AngelheartVial,
                Prop::Vanilla,
                Prop::Vanilla,
                Card::Swamp,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::RakdosCharm])
        .actions(&[
            Action::cast(P0, Card::RakdosCharm),
            Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 2 }),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::assert(Assertion::Life {
                player: P0,
                life: 18,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: Card::AngelheartVial,
                kind: CounterKind::Charge,
                count: 2,
            }),
        ]),
        Scenario::new("each creature's damage is one life loss for its controller")
            .interaction(&[Card::VampireScrivener])
            .battlefield(P0, &[Card::VampireScrivener, Card::Swamp, Card::Mountain])
            .permanents(P0, &[Permanent::new(Prop::Vanilla)])
            .hand(P0, &[Card::RakdosCharm])
            .actions(&[
                ME.casts(Card::RakdosCharm),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                Resolve,
                Resolve,
                Player(P0).life(18),
                Player(P0).counters(Card::VampireScrivener, CounterKind::PlusOne, 1),
            ]),
    ];
}
