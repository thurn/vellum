// Generated from the card store by `just card header`: notes go below the end marker.
//! Icewrought Sentry {2}{U}
//! Creature — Elemental Soldier, 2/3
//!
//! Vigilance
//! Whenever this creature attacks, you may pay {1}{U}. When you do, tap target creature an opponent
//! controls.
//! Whenever you tap an untapped creature an opponent controls, this creature gets +2/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "[A] creature an opponent controls."
const THEIR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::IcewroughtSentry
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{1}{U}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(TargetKind::Permanent, THEIR_CREATURE))
            .effect(&Effect::Tap(target())),
        Ability::triggered(&const { Trigger::taps(Players::You, Subject::A(THEIR_CREATURE)) })
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Icewrought Sentry grows when Ice taps an opposing creature")
                .interaction(&[Card::FireIce])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::IcewroughtSentry, Card::Island, Card::Island])
                .hand(P0, &[Card::FireIce])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &["Alpha Myr"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::Cast {
                        player: P0,
                        card: Card::FireIce,
                        face: FaceIx::BACK,
                        costs: Castings::NONE,
                    },
                    Action::choose(P0, DecisionKind::Target, "Alpha Myr"),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::IcewroughtSentry,
                        token: false,
                        power: 4,
                        toughness: 4,
                    }),
                ]),
        ];
}
