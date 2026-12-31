// Generated from the card store by `just card header`: notes go below the end marker.
//! Hourglass of the Lost {2}{W}
//! Artifact
//!
//! {T}: Add {W}. Put a time counter on this artifact.
//! {T}, Remove X time counters from this artifact and exile it: Return each nonland permanent card
//! with mana value X from your graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourglassOfTheLost
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::White)),
                add_counters(this(), CounterKind::Time, 1),
            ]),
        ),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_x(CounterKind::Time),
            CostPart::EXILE,
        ]))
        .as_a_sorcery()
        .effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                nonland(),
                mana_value_is_x(),
            ]),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hourglass of the Lost at no time counters returns Mox Amber")
                .interaction(&[
                    Card::MoxAmber,
                    Card::Memnite,
                    Card::SolRing,
                    Card::SerraAscendant,
                ])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::HourglassOfTheLost])
                .graveyard(
                    P0,
                    &[
                        Card::MoxAmber,
                        Card::Memnite,
                        Card::SolRing,
                        Card::SolRing,
                        Card::SerraAscendant,
                        Card::Wastes,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::activate(P0, Card::HourglassOfTheLost, 1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::MoxAmber,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::SolRing,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::SerraAscendant,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Wastes,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::HourglassOfTheLost),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::HourglassOfTheLost),
                        count: 0,
                    }),
                ]),
        ];
}
