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
// Provisional (unread eeac491f4295, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LambholtPacifist,
    PrintedShape::LambholtPacifist,
    &[
        Printed::LambholtPacifist.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Attack {
                    attackers: Objects::This,
                    unless_defender_controls: None,
                },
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
