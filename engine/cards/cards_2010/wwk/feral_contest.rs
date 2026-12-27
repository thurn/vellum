// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Contest {3}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. Another target creature blocks it this turn
//! if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralContest
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::creature().distinct(),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: nth_target(1),
                        attackers: target(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOLF: &str = Prop::GreenWhiteCreature;
    const ELK: &str = Prop::Vanilla;
    const SHELTER: &str = Card::Shelter;
    const FOREST: &str = Card::Forest;
    const PLAINS: &str = Card::Plains;

    // That the second creature still has to block when only the first target is illegal is tested in
    // the crate's `illegal_attacker` tests, since both oracles get it wrong.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a second creature that has become an illegal target need not block")
                .interaction(&[SHELTER])
                .hand(P0, &[Card::FeralContest])
                .battlefield(P0, &[WOLF, FOREST, FOREST, FOREST, FOREST])
                .battlefield(P1, &[ELK, PLAINS, PLAINS])
                .hand(P1, &[SHELTER])
                .actions(&[
                    ME.casts(Card::FeralContest),
                    THEM.casts(SHELTER),
                    Resolve,
                    THEM.chooses_color(Colors::GREEN),
                    Resolve,
                    ME.pt(WOLF, 4, 4),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(WOLF),
                    THEM.answers(DecisionKind::Blocker, Pick::Done),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    THEM.controls(ELK, 1),
                ]),
        ];
}
