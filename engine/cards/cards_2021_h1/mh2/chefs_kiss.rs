// Generated from the card store by `just card header`: notes go below the end marker.
//! Chef's Kiss {1}{R}{R}
//! Instant
//!
//! Gain control of target spell that targets only a single permanent or player. Copy it, then
//! reselect the targets at random for the spell and the copy. The new targets can't be you or a
//! permanent you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A single permanent or player" (see CR 115.9c).
const PERMANENT_OR_PLAYER: Recipients = Recipients::Both(each_player(), permanents(Filter::Any));

/// "The new targets can't be you or a permanent you control."
const AT_RANDOM: TargetChange = TargetChange::ReselectAtRandomExcluding(&Filter::Whose(&you()));

pub static CARD: CardDef = Printed::ChefsKiss
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &PERMANENT_OR_PLAYER,
                only: true,
            },
        ))
        .effect(&sequence(&[
            Effect::OnStack(StackEffect::GainControl { of: target() }),
            copy_spell_keeping_targets(target()),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: those(),
                how: AT_RANDOM,
            }),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: AT_RANDOM,
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KISS: &str = Card::ChefsKiss;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The other player is the only target that is neither P0 nor P0's permanent, so both
        // the Bolt taken and its copy must be reselected to them.
        Scenario::new("Chef's Kiss turns Lightning Bolt and its copy on the only other target")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[KISS])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(KISS),
                Resolve,
                stack(2),
                Resolve,
                THEM.life(17),
                Resolve,
                THEM.life(14),
                ME.life(20),
                THEM.has(Zone::Graveyard, BOLT, 1),
            ]),
    ];
}
