// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskwatch Recruiter {1}{G}
//! Creature — Human Warrior Werewolf, 2/2
//!
//! {2}{G}: Look at the top three cards of your library. You may reveal a creature card from among
//! them and put it into your hand. Put the rest on the bottom of your library in any order.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Krallenhorde Howler
//! Creature — Werewolf, 3/3
//!
//! Creature spells you cast cost {1} less to cast.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread a895671ae54a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DuskwatchRecruiter,
    PrintedShape::DuskwatchRecruiter,
    &[
        Printed::DuskwatchRecruiter.abilities(&[
            Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&dig(
                you(),
                3,
                Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
                LibraryOrder::Any,
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::KrallenhordeHowler.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::CREATURE),
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Most(
                        Players::EachPlayer,
                        &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&transform(this())),
        ]),
    ],
);
