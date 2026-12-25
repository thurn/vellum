// Generated from the card store by `just card header`: notes go below the end marker.
//! Mondronen Shaman {3}{R}
//! Creature — Human Shaman Werewolf, 3/2
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Tovolar's Magehunter
//! Creature — Werewolf, 5/5
//!
//! Whenever an opponent casts a spell, this creature deals 2 damage to that player.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 7cf013bbc0e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MondronenShaman,
    PrintedShape::MondronenShaman,
    &[
        Printed::MondronenShaman.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&transform(this()))]),
        Printed::TovolarsMagehunter.abilities(&[
            Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
                .effect(&deal_damage_to(that_player(), 2)),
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
