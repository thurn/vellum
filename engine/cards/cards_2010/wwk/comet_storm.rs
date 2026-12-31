// Generated from the card store by `just card header`: notes go below the end marker.
//! Comet Storm {X}{R}{R}
//! Instant
//!
//! Multikicker {1} (You may pay an additional {1} any number of times as you cast this spell.)
//! Choose any target, then choose another target for each time this spell was kicked. Comet Storm
//! deals X damage to each of them.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CometStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one_and_one_for_each_kick(
            TargetKind::PermanentOrPlayer,
            TargetSpec::any_target().filter,
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: Amount::X,
        })])
    .casting(&[CastingOption::Multikicker(mana("{1}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an unkicked storm deals X damage to its one target")
                .battlefield(P0, &[Card::Mountain; 5])
                .hand(P0, &[Card::CometStorm])
                .actions(&[
                    ME.casts(Card::CometStorm),
                    ME.x(3),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    ME.life(20),
                ]),
            Scenario::new("a twice-kicked storm deals X damage to each of three targets")
                .battlefield(P0, &[Card::Mountain; 7])
                .battlefield(THEM, &[Card::GrizzlyBears])
                .hand(P0, &[Card::CometStorm])
                .actions(&[
                    ME.casts(Card::CometStorm),
                    ME.x(3),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                    ME.targets(Card::GrizzlyBears),
                    ME.targets_player(THEM),
                    ME.targets_player(ME),
                    Resolve,
                    THEM.life(17),
                    ME.life(17),
                ]),
        ];
}
