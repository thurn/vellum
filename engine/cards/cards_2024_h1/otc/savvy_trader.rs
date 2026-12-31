// Generated from the card store by `just card header`: notes go below the end marker.
//! Savvy Trader {3}{G}
//! Creature — Human Citizen, 3/3
//!
//! When this creature enters, exile target permanent card from your graveyard. You may play that
//! card for as long as it remains exiled.
//! Spells you cast from anywhere other than your hand cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavvyTrader
    .abilities(&[
        when_enters(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::CastFromOutsideHand,
            SpellCost::Less(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRADER: &str = Card::SavvyTrader;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The exiled card is cast for 1 less")
            .battlefield(P0, &[Card::Forest; 5])
            .graveyard(P0, &[BEARS])
            .hand(P0, &[TRADER])
            .actions(&[
                ME.casts(TRADER),
                Resolve,
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("Savvy Trader makes a spell cast from exile cost {1} less")
            .interaction(&[Card::BaneslayerAngel, Card::Savannah])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Savannah,
                    Card::Savannah,
                    Card::Savannah,
                    Card::Savannah,
                ],
            )
            .hand(P0, &[Card::SavvyTrader])
            .graveyard(P0, &[Card::BaneslayerAngel])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SavvyTrader),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::BaneslayerAngel),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::BaneslayerAngel),
                    count: 0,
                }),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P0, Card::BaneslayerAngel),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Savannah,
                    count: 4,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Savannah,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BaneslayerAngel,
                    count: 1,
                }),
            ]),
    ];
}
