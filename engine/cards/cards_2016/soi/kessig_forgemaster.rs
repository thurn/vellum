// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Forgemaster {1}{R}
//! Creature — Human Shaman Werewolf, 2/1
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to
//! that creature.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Flameheart Werewolf
//! Creature — Werewolf, 3/2
//!
//! Whenever this creature blocks or becomes blocked by a creature, this creature deals 2 damage to
//! that creature.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 552bac856066, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KessigForgemaster,
    PrintedShape::KessigForgemaster,
    &[
        Printed::KessigForgemaster.abilities(&[
            Ability::triggered(
                &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
            )
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(Objects::TriggeredOn),
                amount: Amount::Fixed(1),
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::FlameheartWerewolf.abilities(&[
            Ability::triggered(
                &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
            )
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(Objects::TriggeredOn),
                amount: Amount::Fixed(2),
            }),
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
