// Generated from the card store by `just card header`: notes go below the end marker.
//! Yare {2}{W}
//! Instant
//!
//! Target creature defending player controls gets +3/+0 until end of turn. That creature can block
//! up to two additional creatures this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Only while creatures attack is there a defending player, so without an attacker the spell has no
// target and can't be cast.
static ATTACKED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::Attacking)),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::Yare
    .cast_only_if(&ATTACKED)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&DEFENDING_PLAYERS),
        ])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 0)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlockAdditional(target(), 2),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Yare has a defending creature block a second attacker")
                .interaction(&[Card::CrawWurm])
                .battlefield(P0, &[Card::CrawWurm, Prop::Vanilla])
                .battlefield(
                    P1,
                    &[
                        Prop::GreenCreature,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P1, &[Card::Yare])
                .actions(&[
                    ME.attacks_with(Card::CrawWurm),
                    ME.attacks_with(Prop::Vanilla),
                    THEM.casts(Card::Yare),
                    THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                    THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                    THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                    THEM.chooses(DecisionKind::DamageDivision, Card::CrawWurm),
                    THEM.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(20),
                    THEM.controls(Prop::GreenCreature, 0),
                ]),
        ];
}
