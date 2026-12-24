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
