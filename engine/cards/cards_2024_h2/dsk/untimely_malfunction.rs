// Generated from the card store by `just card header`: notes go below the end marker.
//! Untimely Malfunction {1}{R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Change the target of target spell or ability with a single target.
//! • One or two target creatures can't block this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntimelyMalfunction
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        ),
        Mode::new(
            &Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }),
            &[TargetSpec::spell_or_ability().with_a_single_target()],
        ),
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[TargetSpec::up_to(2, TargetKind::Permanent, creature()).range(1, 2)],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MALFUNCTION: &str = Card::UntimelyMalfunction;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Untimely Malfunction destroys a target artifact")
            .hand(P0, &[MALFUNCTION])
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[Prop::Artifact])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Plains])
            .actions(&[
                // The only legal mode and its only target are chosen for the player.
                ME.casts(MALFUNCTION),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Artifact, 1),
                ME.has(Zone::Graveyard, MALFUNCTION, 1),
            ]),
    ];
}
