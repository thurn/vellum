// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Uniform {U}
//! Instant
//!
//! Choose target creature you control and target Equipment. Gain control of that Equipment until
//! end of turn. Attach it to the chosen creature. When you lose control of that Equipment this
//! turn, if it's attached to a creature you control, unattach it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The spell carries the Equipment to ability 1, which waits for its controller to lose control
/// of it: at the latest when this spell's effect ends in the cleanup step.
pub static CARD: CardDef = Printed::StolenUniform
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::Subtype(Subtype::Equipment)),
            ])
            .effect(&sequence(&[
                modify(nth_target(1), &[Modification::Control], Duration::EndOfTurn),
                attach(nth_target(1), target()),
                delay_with(1, nth_target(1)),
            ])),
        Ability::triggered(
            &Trigger::control_changes(
                Subject::Carried(Filter::Subtype(Subtype::Equipment)),
                Players::EachPlayer,
                Players::You,
            )
            .next_this_turn(),
        )
        .only_if(&Condition::Is(
            carried_object(),
            Filter::AttachedTo(&permanents(creature_you_control())),
        ))
        .effect(&Effect::Unattach(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The Equipment is still a legal target, so its control changes, and it is attached to
        // nothing.
        Scenario::new("Stolen Uniform takes the Equipment when its creature is gone")
            .hand(P0, &[Card::StolenUniform])
            .battlefield(P0, &[Prop::Vanilla, Card::Island])
            .battlefield(
                P1,
                &[Prop::Equipment, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(Card::StolenUniform),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.controls(Prop::Equipment, 1),
                THEM.controls(Prop::Equipment, 0),
            ]),
    ];
}
