// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Veteran {3}{W}
//! Creature — Rhino Soldier, 2/4
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! Whenever this creature attacks, tap target creature an opponent controls.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxVeteran
    .abilities(&[
        Ability::battle_cry(),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VETERAN: &str = Card::RhoxVeteran;

    pub const SCENARIOS: &[Scenario] = &[
        // The attack trigger taps the opponent's only creature.
        Scenario::new("Rhox Veteran attacking taps an opponent's creature")
            .battlefield(P0, &[VETERAN])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(VETERAN),
                Action::order_trigger(P0, VETERAN, 0),
                // The tapped creature can't block, so the 2 damage gets through.
                THEM.life(18),
            ]),
    ];
}
