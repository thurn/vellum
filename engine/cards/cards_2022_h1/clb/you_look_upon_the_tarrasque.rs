// Generated from the card store by `just card header`: notes go below the end marker.
//! You Look Upon the Tarrasque {4}{G}
//! Instant
//!
//! Choose one —
//! • Run and Hide — Prevent all combat damage that would be dealt to you and creatures you control
//! this turn.
//! • Gather Your Courage — Target creature gets +5/+5 and gains indestructible until end of turn.
//! All creatures your opponents control able to block that creature this turn do so.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouLookUponTheTarrasque
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &prevent_damage(
                Recipients::Both(Players::You, permanents(creature_you_control())),
                Prevention::All,
                None,
                PreventSide::To,
                true,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Run and Hide")),
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(5, 5),
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    ],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::MustBlockBy {
                            attackers: target(),
                            blockers: &Filter::Whose(&Players::EachOpponent),
                        },
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Gather Your Courage")),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The opponent's creatures must block the creature that gets +5/+5")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Prop::Vanilla,
                    ],
                )
                .hand(P0, &[Card::YouLookUponTheTarrasque])
                .battlefield(P1, &[Card::WindDrake])
                .at(1, P0, TurnStep::PrecombatMain)
                .actions(&[
                    ME.casts(Card::YouLookUponTheTarrasque),
                    ME.deciding(DecisionKind::Mode, 2),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.has(Zone::Graveyard, Card::WindDrake, 1),
                    THEM.life(20),
                ]),
        ];
}
