// Generated from the card store by `just card header`: notes go below the end marker.
//! Icefall Regent {3}{U}{U}
//! Creature — Dragon, 4/3
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's untap step for as long as you control this creature.
//! Spells your opponents cast that target this creature cost {2} more to cast.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcefallRegent
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
                },
            ])),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REGENT: &str = Card::IcefallRegent;

    pub const SCENARIOS: &[Scenario] = &[
        // The tapped creature stays tapped through its controller's untap step while you control
        // Icefall Regent, and untaps once Icefall Regent leaves the battlefield.
        Scenario::new("Icefall Regent keeps target tapped until Regent leaves")
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .hand(P0, &[REGENT])
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, REGENT, 1),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        // If another player gains control of Icefall Regent, the lock ends and does not return
        // even if you later regain control of Icefall Regent.
        Scenario::new("Icefall Regent losing control ends the lock permanently")
            .interaction(&[Card::ControlMagic])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .hand(P0, &[REGENT, Prop::Removal])
            .battlefield(P0, &[Card::Island; 8])
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Card::ControlMagic])
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
                THEM.casts(Card::ControlMagic),
                THEM.targets(REGENT),
                Resolve,
                THEM.controls(REGENT, 1),
                THEM.passes(),
                ME.casts(Prop::Removal),
                ME.targets(Card::ControlMagic),
                ME.controls(REGENT, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        // The ability stopping the creature from untapping continues to apply even if the
        // creature changes controllers.
        Scenario::new("Icefall Regent lock persists if target changes controller")
            .interaction(&[Card::ControlMagic])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .hand(P0, &[REGENT, Card::ControlMagic])
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::ControlMagic),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(5, TurnStep::PrecombatMain),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        // If Icefall Regent leaves before its enters trigger resolves, the creature is tapped
        // but the untap lock does not start (CR 611.2b).
        Scenario::new("Icefall Regent bounced in response taps without locking")
            .hand(P0, &[REGENT])
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, REGENT, 1),
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 0),
            ]),
        // An already tapped creature can be targeted; it stays tapped and doesn't untap.
        Scenario::new("Icefall Regent locks an already tapped creature")
            .hand(P0, &[REGENT])
            .battlefield(P0, &[Card::Island; 5])
            .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        // An Aura spell cast by an opponent targeting Icefall Regent costs {2} more, while an
        // Aura spell you cast targeting it, an Aura targeting another creature, and an activated
        // ability targeting it do not.
        Scenario::new("Icefall Regent taxes Aura spells but not activated abilities")
            .interaction(&[Card::HolyStrength, Card::QuirionRanger])
            .hand(P0, &[REGENT, Card::HolyStrength])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::QuirionRanger,
                ],
            )
            // The Forest is played after the taxes are paid, so that only Plains can pay them.
            .hand(P1, &[Card::HolyStrength, Card::HolyStrength, Card::Forest])
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Card::HolyStrength),
                ME.targets(REGENT),
                Resolve,
                ME.tapped(Card::Plains, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::HolyStrength),
                THEM.targets(REGENT),
                Resolve,
                THEM.tapped(Card::Plains, 3),
                THEM.casts(Card::HolyStrength),
                THEM.targets(Prop::Vanilla),
                Resolve,
                THEM.tapped(Card::Plains, 4),
                THEM.plays(Card::Forest),
                THEM.activates(Card::QuirionRanger, 0),
                THEM.targets(REGENT),
                Resolve,
                THEM.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
