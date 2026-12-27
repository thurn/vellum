// Generated from the card store by `just card header`: notes go below the end marker.
//! Self-Inflicted Wound {1}{B}
//! Sorcery
//!
//! Target opponent sacrifices a green or white creature of their choice. If that player does, they
//! lose 2 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelfInflictedWound
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(
                target_player(),
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::GREEN),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE),
                    ]),
                ]),
                1,
            ),
            if_then(Condition::Did, &lose_life(target_player(), 2)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With no green or white creature to sacrifice, no life is lost")
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::SelfInflictedWound])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::SelfInflictedWound),
                    Resolve,
                    THEM.controls(Prop::Vanilla, 1),
                    THEM.life(20),
                ]),
        ];
}
