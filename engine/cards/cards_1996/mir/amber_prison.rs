// Generated from the card store by `just card header`: notes go below the end marker.
//! Amber Prison {4}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {4}, {T}: Tap target artifact, creature, or land. That permanent doesn't untap during its
//! controller's untap step for as long as this artifact remains tapped.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmberPrison
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND),
            )))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::TAPPED),
                },
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRISON: &str = Card::AmberPrison;

    pub const SCENARIOS: &[Scenario] = &[
        // Kept tapped during your untap step, the locked permanent stays tapped.
        Scenario::new("Amber Prison kept tapped keeps target tapped")
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .battlefield(
                P0,
                &[
                    PRISON,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(PRISON, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(PRISON),
                ME.tapped(PRISON, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        // Choosing to untap Amber Prison leaves its own locked permanent tapped for that untap
        // step (CR 502.3), and the permanent untaps on the next untap step.
        Scenario::new("Amber Prison untapping frees target on the next untap step")
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .battlefield(
                P0,
                &[
                    PRISON,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(PRISON, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(PRISON, 0),
                ME.tapped(Prop::Vanilla, 1),
                advance_to(5, TurnStep::PrecombatMain),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        // If Amber Prison leaves the battlefield, the target untaps in its next untap step.
        Scenario::new("Amber Prison leaving frees the target")
            .battlefield(
                P0,
                &[
                    PRISON,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(PRISON, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                ME.passes(),
                THEM.casts(Prop::Removal),
                ME.has(Zone::Hand, PRISON, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        // An already tapped land can be targeted and stays tapped while Amber Prison remains
        // tapped.
        Scenario::new("Amber Prison locks an already tapped land")
            .battlefield(
                P0,
                &[
                    PRISON,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .permanents(P1, &[Permanent::new(Card::Island).tapped()])
            .actions(&[
                ME.activates(PRISON, 1),
                ME.targets(Card::Island),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Card::Island, 1),
            ]),
        // If the locked permanent changes controller, it still doesn't untap while Amber Prison
        // remains tapped.
        Scenario::new("Amber Prison lock persists if target changes controller")
            .interaction(&[Card::ControlMagic])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .battlefield(
                P0,
                &[
                    PRISON,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::ControlMagic])
            .actions(&[
                ME.activates(PRISON, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(PRISON),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                advance_to(4, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(PRISON),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Amber Prison stays tapped while Rubinia Soulsinger untaps")
            .interaction(&[Card::RubiniaSoulsinger])
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(PRISON).tapped(),
                    Permanent::new(Card::RubiniaSoulsinger).tapped(),
                ],
            )
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.picks_up_to(PRISON),
                ME.done_picking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(PRISON, 1),
                ME.tapped(Card::RubiniaSoulsinger, 0),
            ]),
    ];
}
