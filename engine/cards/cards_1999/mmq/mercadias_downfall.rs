// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercadia's Downfall {2}{R}
//! Instant
//!
//! Each attacking creature gets +1/+0 until end of turn for each nonbasic land defending player
//! controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The nonbasic lands of the defending player of the creature being modified.
static THEIR_NONBASIC_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    nonbasic_land(),
    Filter::Whose(&Players::DefendingPlayer),
])));

pub static CARD: CardDef = Printed::MercadiasDownfall
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::plus_pt_by(
            &THEIR_NONBASIC_LANDS,
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).says_each()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_scenario_types::advance_to;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each attacker counts the nonbasic lands of the player it attacks")
                .seats(3)
                .hand(P0, &[Card::MercadiasDownfall])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::SavannahLions,
                        Card::GrizzlyBears,
                    ],
                )
                .battlefield(P1, &[Prop::NonbasicLand, Prop::NonbasicLand])
                .battlefield(P2, &[Card::Mountain])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::SavannahLions),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                    ME.attacks_with(Card::GrizzlyBears),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                    ME.casts(Card::MercadiasDownfall),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    Player(P1).life(16),
                    Player(P2).life(18),
                ]),
        ];
}
