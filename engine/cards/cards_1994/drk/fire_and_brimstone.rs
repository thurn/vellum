// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire and Brimstone {3}{W}{W}
//! Instant
//!
//! Fire and Brimstone deals 4 damage to target player who attacked this turn and 4 damage to you.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireAndBrimstone
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Player,
            Filter::Whose(&Players::AttackedThisTurn),
        ))
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Players(target_player()), Amount::Fixed(4)),
                (Recipients::Players(Players::You), Amount::Fixed(4)),
            ],
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRE: &str = Card::FireAndBrimstone;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A player who attacked and the caster are each dealt 4 damage")
                .battlefield(P0, &[Prop::Vanilla])
                .battlefield(
                    P1,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P1, &[FIRE])
                .actions(&[
                    ME.attacks_with(Prop::Vanilla),
                    THEM.casts(FIRE),
                    ME.life(16),
                    THEM.life(14),
                ]),
        ];
}
