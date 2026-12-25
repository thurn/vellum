// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Agony {R}
//! Sorcery
//!
//! Choose two target creatures controlled by the same opponent. That player chooses one of those
//! creatures. Trial of Agony deals 5 damage to that creature, and the other can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TARGET_CREATURES: Objects = target();

pub static CARD: CardDef = Printed::TrialOfAgony
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            )
            .sharing(Quality::Controller),
        )
        .effect(&sequence(&[
            choose(
                Players::ControllerOf(target()),
                target(),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(those()),
                amount: Amount::Fixed(5),
            },
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::Block(Objects::ExceptThose(&TARGET_CREATURES)),
                    when: When::Never,
                },
                duration: Duration::EndOfTurn,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("opponent chooses one to take 5 damage and the other cannot block")
                .hand(P0, &[Card::TrialOfAgony])
                .battlefield(P0, &[Card::Mountain, Card::GrizzlyBears])
                .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
                .actions(&[
                    ME.casts(Card::TrialOfAgony),
                    ME.targets(Card::GrizzlyBears),
                    Resolve,
                    THEM.picks(Card::GrizzlyBears),
                    THEM.controls(Card::GrizzlyBears, 0),
                    THEM.controls(Card::HillGiant, 1),
                    ME.attacks_with(Card::GrizzlyBears),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(18),
                ]),
        ];
}
