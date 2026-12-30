// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Wire {3}
//! Artifact
//!
//! Fading 4 (This artifact enters with four fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or
//! land they control for each fade counter on this artifact.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The untapped artifacts, creatures and lands.
const UNTAPPED: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Types(Types::LAND),
    ]),
    Filter::Not(&Filter::Tapped),
]);

pub static CARD: CardDef = Printed::TangleWire
    .abilities(&[
        Ability::fading(4),
        Ability::fading_upkeep(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                Effect::ChooseCards {
                    player: that_player(),
                    among: permanents_controlled_by(&Players::ThatPlayer, UNTAPPED),
                    count: Amount::Counters(Objects::This, CounterKind::Fade),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                Effect::Tap(those()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A player with fewer permanents than fade counters taps them all")
                .permanents(
                    P0,
                    &[Permanent::new(Card::TangleWire).counters(CounterKind::Fade, 3)],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .actions(&[
                    advance_to(2, TurnStep::Draw),
                    THEM.tapped(Prop::GreenCreature, 1),
                ]),
        ];
}
