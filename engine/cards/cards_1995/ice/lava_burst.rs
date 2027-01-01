// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Burst {X}{R}
//! Sorcery
//!
//! Lava Burst deals X damage to any target. If Lava Burst would deal damage to a creature, that
//! damage can't be prevented or dealt instead to another permanent or player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LavaBurst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::Damage(DamageInstruction::DealDamageUnstoppable {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature's prevention shield does not stop it")
                .interaction(&[Card::SamiteHealer])
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
                .hand(P0, &[Card::LavaBurst])
                .battlefield(P1, &[Card::SamiteHealer, Card::GrizzlyBears])
                .actions(&[
                    ME.casts(Card::LavaBurst),
                    ME.x(2),
                    ME.targets(Card::GrizzlyBears),
                    THEM.activates(Card::SamiteHealer, 0),
                    THEM.targets(Card::GrizzlyBears),
                    Resolve,
                    THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ]),
        ];
}
