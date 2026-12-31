// Generated from the card store by `just card header`: notes go below the end marker.
//! Lambholt Pacifist {1}{G}
//! Creature — Human Shaman Werewolf, 3/3
//!
//! This creature can't attack unless you control a creature with power 4 or greater.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Lambholt Butcher
//! Creature — Werewolf, 4/4
//!
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LambholtPacifist,
    PrintedShape::LambholtPacifist,
    &[
        Printed::LambholtPacifist.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Attack(Objects::This),
                when: When::Never,
            })
            .only_if(&Condition::Not(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::LambholtButcher.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachPlayer,
                &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&transform(this()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Clone of Lambholt Pacifist does not transform when the Pacifist does")
                .interaction(&[Card::Clone])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Forest, Card::Forest])
                .hand(P0, &[Card::LambholtPacifist])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[Card::Island, Card::Island, Card::Island, Card::Island],
                )
                .hand(P1, &[Card::Clone])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LambholtPacifist),
                    Action::cast(P1, Card::Clone),
                    Action::choose(P1, DecisionKind::ChooseUpTo, Card::LambholtPacifist),
                    Action::AdvanceTo {
                        turn: 4,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::LambholtButcher,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::LambholtPacifist,
                        count: 1,
                    }),
                ]),
        ];
}
